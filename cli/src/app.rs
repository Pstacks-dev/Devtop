use crate::docker::{ContainerEntry, DockerClient};
use crate::logs::LogTailer;
use crate::ports::{scan_ports_and_system, PortEntry, SystemSnapshot};
use crate::process::ProcessManager;
use ratatui::widgets::TableState;
use tokio::sync::mpsc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveTab {
    Ports,
    Docker,
    Proxy,
    Workspace,
    Network,
}

impl ActiveTab {
    pub fn next(self) -> Self {
        match self {
            Self::Ports => Self::Docker,
            Self::Docker => Self::Proxy,
            Self::Proxy => Self::Workspace,
            Self::Workspace => Self::Network,
            Self::Network => Self::Ports,
        }
    }

    pub fn index(self) -> usize {
        match self {
            Self::Ports => 0,
            Self::Docker => 1,
            Self::Proxy => 2,
            Self::Workspace => 3,
            Self::Network => 4,
        }
    }
}

pub enum BgEvent {
    PortsRefreshed {
        ports: Vec<PortEntry>,
        system: SystemSnapshot,
    },
    ContainersRefreshed {
        available: bool,
        containers: Vec<ContainerEntry>,
        error: Option<String>,
    },
    StatusMessage(String, bool),
    ProcessRestarted {
        old_pid: u32,
        new_pid: u32,
    },
}

pub struct App {
    pub should_quit: bool,
    pub tab: ActiveTab,
    pub ports: Vec<PortEntry>,
    pub containers: Vec<ContainerEntry>,
    pub docker_available: bool,
    pub docker_error: Option<String>,
    pub system: SystemSnapshot,

    pub ports_state: TableState,
    pub containers_state: TableState,

    pub search_mode: bool,
    pub search_query: String,

    pub status_msg: String,
    pub status_is_err: bool,

    pub log_tailer: LogTailer,
    pub process_mgr: ProcessManager,
    pub bg_tx: mpsc::UnboundedSender<BgEvent>,
}

impl App {
    pub fn new(bg_tx: mpsc::UnboundedSender<BgEvent>) -> Self {
        let mut ports_state = TableState::default();
        ports_state.select(Some(0));
        let mut containers_state = TableState::default();
        containers_state.select(Some(0));

        Self {
            should_quit: false,
            tab: ActiveTab::Ports,
            ports: Vec::new(),
            containers: Vec::new(),
            docker_available: true,
            docker_error: None,
            system: SystemSnapshot::default(),
            ports_state,
            containers_state,
            search_mode: false,
            search_query: String::new(),
            status_msg: "Ready — j/k navigate | / filter | r restart | x kill | l logs | q quit"
                .to_string(),
            status_is_err: false,
            log_tailer: LogTailer::new(),
            process_mgr: ProcessManager::new(),
            bg_tx,
        }
    }

    pub fn filtered_ports(&self) -> Vec<&PortEntry> {
        if self.search_query.is_empty() {
            return self.ports.iter().collect();
        }
        let q = self.search_query.to_lowercase();
        self.ports
            .iter()
            .filter(|p| {
                p.display_label.to_lowercase().contains(&q)
                    || p.process_name.to_lowercase().contains(&q)
                    || p.port.to_string().contains(&q)
                    || p.pid.to_string().contains(&q)
            })
            .collect()
    }

    pub fn filtered_containers(&self) -> Vec<&ContainerEntry> {
        if self.search_query.is_empty() {
            return self.containers.iter().collect();
        }
        let q = self.search_query.to_lowercase();
        self.containers
            .iter()
            .filter(|c| {
                c.name.to_lowercase().contains(&q)
                    || c.image.to_lowercase().contains(&q)
                    || c.state.to_lowercase().contains(&q)
            })
            .collect()
    }

    pub fn move_down(&mut self) {
        match self.tab {
            ActiveTab::Ports => {
                let len = self.filtered_ports().len();
                if len == 0 {
                    return;
                }
                let idx = self.ports_state.selected().unwrap_or(0);
                self.ports_state.select(Some((idx + 1) % len));
            }
            ActiveTab::Docker => {
                let len = self.filtered_containers().len();
                if len == 0 {
                    return;
                }
                let idx = self.containers_state.selected().unwrap_or(0);
                self.containers_state.select(Some((idx + 1) % len));
            }
            _ => {}
        }
    }

    pub fn move_up(&mut self) {
        match self.tab {
            ActiveTab::Ports => {
                let len = self.filtered_ports().len();
                if len == 0 {
                    return;
                }
                let idx = self.ports_state.selected().unwrap_or(0);
                self.ports_state
                    .select(Some(if idx == 0 { len - 1 } else { idx - 1 }));
            }
            ActiveTab::Docker => {
                let len = self.filtered_containers().len();
                if len == 0 {
                    return;
                }
                let idx = self.containers_state.selected().unwrap_or(0);
                self.containers_state
                    .select(Some(if idx == 0 { len - 1 } else { idx - 1 }));
            }
            _ => {}
        }
    }

    pub fn selected_port(&self) -> Option<PortEntry> {
        let list = self.filtered_ports();
        let idx = self.ports_state.selected()?;
        list.get(idx).map(|p| (*p).clone())
    }

    pub fn selected_container(&self) -> Option<ContainerEntry> {
        let list = self.filtered_containers();
        let idx = self.containers_state.selected()?;
        list.get(idx).map(|c| (*c).clone())
    }

    pub fn trigger_refresh(&self) {
        let pm = self.process_mgr.clone();
        let tx = self.bg_tx.clone();
        tokio::spawn(async move {
            let managed = pm.managed_pids().await;
            if let Ok((ports, system)) = scan_ports_and_system(&managed).await {
                let _ = tx.send(BgEvent::PortsRefreshed { ports, system });
            }
        });

        let tx2 = self.bg_tx.clone();
        tokio::spawn(async move {
            match DockerClient::list_containers().await {
                Ok(containers) => {
                    let _ = tx2.send(BgEvent::ContainersRefreshed {
                        available: true,
                        containers,
                        error: None,
                    });
                }
                Err(e) => {
                    let _ = tx2.send(BgEvent::ContainersRefreshed {
                        available: false,
                        containers: Vec::new(),
                        error: Some(e.to_string()),
                    });
                }
            }
        });
    }

    pub fn kill_selected(&mut self, force: bool) {
        if self.tab != ActiveTab::Ports {
            return;
        }
        let Some(entry) = self.selected_port() else {
            return;
        };
        let pm = self.process_mgr.clone();
        let tx = self.bg_tx.clone();
        let sig_label = if force { "SIGKILL" } else { "SIGTERM" };
        self.set_status(
            format!("Sending {} to {} (PID {})...", sig_label, entry.display_label, entry.pid),
            false,
        );
        tokio::spawn(async move {
            match pm.kill_process(entry.pid, force).await {
                Ok(()) => {
                    let _ = tx.send(BgEvent::StatusMessage(
                        format!("Killed PID {} ({})", entry.pid, sig_label),
                        false,
                    ));
                    let managed = pm.managed_pids().await;
                    if let Ok((ports, system)) = scan_ports_and_system(&managed).await {
                        let _ = tx.send(BgEvent::PortsRefreshed { ports, system });
                    }
                }
                Err(e) => {
                    let _ = tx.send(BgEvent::StatusMessage(format!("Kill failed: {e}"), true));
                }
            }
        });
    }

    pub fn restart_selected(&mut self) {
        match self.tab {
            ActiveTab::Ports => {
                let Some(entry) = self.selected_port() else {
                    return;
                };
                let pm = self.process_mgr.clone();
                let tx = self.bg_tx.clone();
                self.set_status(
                    format!("Restarting {} (PID {})...", entry.display_label, entry.pid),
                    false,
                );
                tokio::spawn(async move {
                    match pm.restart_process(entry.pid).await {
                        Ok(new_pid) => {
                            let _ = tx.send(BgEvent::ProcessRestarted {
                                old_pid: entry.pid,
                                new_pid,
                            });
                            let managed = pm.managed_pids().await;
                            if let Ok((ports, system)) = scan_ports_and_system(&managed).await {
                                let _ = tx.send(BgEvent::PortsRefreshed { ports, system });
                            }
                        }
                        Err(e) => {
                            let _ = tx.send(BgEvent::StatusMessage(
                                format!("Restart failed: {e}"),
                                true,
                            ));
                        }
                    }
                });
            }
            ActiveTab::Docker => {
                self.container_action_selected("restart");
            }
            _ => {}
        }
    }

    pub fn toggle_container_selected(&mut self) {
        if self.tab != ActiveTab::Docker {
            return;
        }
        let Some(c) = self.selected_container() else {
            return;
        };
        let action = if c.state.eq_ignore_ascii_case("running") {
            "stop"
        } else {
            "start"
        };
        self.container_action_selected(action);
    }

    pub fn container_action_selected(&mut self, action: &'static str) {
        let Some(c) = self.selected_container() else {
            return;
        };
        let tx = self.bg_tx.clone();
        self.set_status(format!("Docker {action} {}...", c.name), false);
        tokio::spawn(async move {
            match DockerClient::container_action(&c.id, action).await {
                Ok(()) => {
                    let _ = tx.send(BgEvent::StatusMessage(
                        format!("Container {} {}ed", c.name, action),
                        false,
                    ));
                    if let Ok(containers) = DockerClient::list_containers().await {
                        let _ = tx.send(BgEvent::ContainersRefreshed {
                            available: true,
                            containers,
                            error: None,
                        });
                    }
                }
                Err(e) => {
                    let _ = tx.send(BgEvent::StatusMessage(
                        format!("Docker {action} failed: {e}"),
                        true,
                    ));
                }
            }
        });
    }

    pub async fn toggle_or_tail_logs(&mut self, force_open: bool) {
        if self.log_tailer.open && !force_open {
            self.log_tailer.open = false;
            self.log_tailer.stop();
            return;
        }

        match self.tab {
            ActiveTab::Ports => {
                if let Some(p) = self.selected_port() {
                    self.log_tailer
                        .start_process(p.pid, p.display_label, &self.process_mgr)
                        .await;
                }
            }
            ActiveTab::Docker => {
                if let Some(c) = self.selected_container() {
                    self.log_tailer.start_container(c.id, c.name);
                }
            }
            _ => {
                self.log_tailer.open = !self.log_tailer.open;
            }
        }
    }

    pub fn set_status(&mut self, msg: String, is_err: bool) {
        self.status_msg = msg;
        self.status_is_err = is_err;
    }

    pub fn handle_bg_event(&mut self, ev: BgEvent) {
        match ev {
            BgEvent::PortsRefreshed { ports, system } => {
                self.ports = ports;
                self.system = system;
                let len = self.filtered_ports().len();
                if len == 0 {
                    self.ports_state.select(None);
                } else if self.ports_state.selected().unwrap_or(0) >= len {
                    self.ports_state.select(Some(len - 1));
                } else if self.ports_state.selected().is_none() {
                    self.ports_state.select(Some(0));
                }
            }
            BgEvent::ContainersRefreshed {
                available,
                containers,
                error,
            } => {
                self.docker_available = available;
                self.containers = containers;
                self.docker_error = error;
                let len = self.filtered_containers().len();
                if len == 0 {
                    self.containers_state.select(None);
                } else if self.containers_state.selected().unwrap_or(0) >= len {
                    self.containers_state.select(Some(len - 1));
                } else if self.containers_state.selected().is_none() {
                    self.containers_state.select(Some(0));
                }
            }
            BgEvent::StatusMessage(msg, is_err) => {
                self.set_status(msg, is_err);
            }
            BgEvent::ProcessRestarted { old_pid, new_pid } => {
                self.set_status(
                    format!("Restarted PID {} -> new managed PID {} (press 'l' for live logs)", old_pid, new_pid),
                    false,
                );
            }
        }
    }
}
