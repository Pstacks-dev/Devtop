use crate::docker::DockerClient;
use crate::process::ProcessManager;
use chrono::Utc;
use std::collections::VecDeque;
use tokio::sync::mpsc;
use tokio::task::JoinHandle;

#[derive(Debug, Clone)]
pub struct LogLine {
    pub timestamp: String,
    pub stream: String,
    pub text: String,
}

#[derive(Debug, Clone)]
pub enum LogTarget {
    Process { pid: u32, label: String },
    Container { id: String, label: String },
}

pub struct LogTailer {
    pub open: bool,
    pub target: Option<LogTarget>,
    pub lines: VecDeque<LogLine>,
    pub scroll_offset: usize,
    pub auto_scroll: bool,
    task: Option<JoinHandle<()>>,
    rx: Option<mpsc::UnboundedReceiver<LogLine>>,
}

impl LogTailer {
    pub fn new() -> Self {
        Self {
            open: false,
            target: None,
            lines: VecDeque::with_capacity(1000),
            scroll_offset: 0,
            auto_scroll: true,
            task: None,
            rx: None,
        }
    }

    pub fn stop(&mut self) {
        if let Some(handle) = self.task.take() {
            handle.abort();
        }
        self.rx = None;
    }

    pub async fn start_process(
        &mut self,
        pid: u32,
        label: String,
        process_mgr: &ProcessManager,
    ) {
        self.stop();
        self.lines.clear();
        self.open = true;
        self.auto_scroll = true;
        self.scroll_offset = 0;
        self.target = Some(LogTarget::Process { pid, label });

        let (tx, rx) = mpsc::unbounded_channel::<LogLine>();
        self.rx = Some(rx);

        if let Some((history, mut bcast_rx)) = process_mgr.subscribe_logs(pid, 200).await {
            for h in history {
                self.push_line(LogLine {
                    timestamp: h.timestamp,
                    stream: h.stream,
                    text: h.line,
                });
            }
            let handle = tokio::spawn(async move {
                while let Ok(entry) = bcast_rx.recv().await {
                    if tx
                        .send(LogLine {
                            timestamp: entry.timestamp,
                            stream: entry.stream,
                            text: entry.line,
                        })
                        .is_err()
                    {
                        break;
                    }
                }
            });
            self.task = Some(handle);
        } else {
            self.push_line(LogLine {
                timestamp: Utc::now().format("%H:%M:%S").to_string(),
                stream: "system".to_string(),
                text: format!(
                    "PID {} is an external process. Press 'r' to restart it under DevTop to capture live stdout/stderr.",
                    pid
                ),
            });
        }
    }

    pub fn start_container(&mut self, id: String, label: String) {
        self.stop();
        self.lines.clear();
        self.open = true;
        self.auto_scroll = true;
        self.scroll_offset = 0;
        self.target = Some(LogTarget::Container {
            id: id.clone(),
            label,
        });

        let (tx, rx) = mpsc::unbounded_channel::<LogLine>();
        self.rx = Some(rx);

        let (d_tx, mut d_rx) = mpsc::unbounded_channel();
        match DockerClient::spawn_logs(id, d_tx) {
            Ok(docker_handle) => {
                let fwd = tokio::spawn(async move {
                    while let Some(item) = d_rx.recv().await {
                        if tx
                            .send(LogLine {
                                timestamp: item.timestamp,
                                stream: item.stream,
                                text: item.line,
                            })
                            .is_err()
                        {
                            break;
                        }
                    }
                    docker_handle.abort();
                });
                self.task = Some(fwd);
            }
            Err(e) => {
                self.push_line(LogLine {
                    timestamp: Utc::now().format("%H:%M:%S").to_string(),
                    stream: "system".to_string(),
                    text: format!("Failed to tail container logs: {e}"),
                });
            }
        }
    }

    pub fn drain(&mut self) {
        let mut drained = Vec::new();
        if let Some(ref mut rx) = self.rx {
            while let Ok(line) = rx.try_recv() {
                drained.push(line);
            }
        }
        for line in drained {
            self.push_line(line);
        }
    }

    fn push_line(&mut self, line: LogLine) {
        if self.lines.len() >= 1000 {
            self.lines.pop_front();
        }
        self.lines.push_back(line);
    }
}
