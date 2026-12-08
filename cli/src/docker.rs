use anyhow::{anyhow, Result};
use bollard::container::{
    ListContainersOptions, LogsOptions, RestartContainerOptions, StartContainerOptions,
    StopContainerOptions,
};
use bollard::Docker;
use chrono::Utc;
use futures_util::StreamExt;
use tokio::sync::mpsc;
use tokio::task::JoinHandle;

#[derive(Debug, Clone)]
pub struct ContainerEntry {
    pub id: String,
    pub short_id: String,
    pub name: String,
    pub image: String,
    pub state: String,
    pub status: String,
    pub compose_project: Option<String>,
    pub ports_summary: String,
}

#[derive(Debug, Clone)]
pub struct ContainerLogLine {
    pub stream: String,
    pub line: String,
    pub timestamp: String,
}

#[derive(Clone)]
pub struct DockerClient;

impl DockerClient {
    pub fn connect() -> Result<Docker> {
        Docker::connect_with_local_defaults()
            .map_err(|e| anyhow!("Docker daemon unreachable: {e}"))
    }

    pub async fn list_containers() -> Result<Vec<ContainerEntry>> {
        let docker = Self::connect()?;
        let items = docker
            .list_containers(Some(ListContainersOptions::<String> {
                all: true,
                ..Default::default()
            }))
            .await?;

        let mut list = Vec::with_capacity(items.len());
        for c in items {
            let id = c.id.unwrap_or_default();
            let short_id: String = id.chars().take(12).collect();
            let name = c
                .names
                .as_ref()
                .and_then(|n| n.first())
                .map(|s| s.trim_start_matches('/').to_string())
                .unwrap_or_else(|| short_id.clone());

            let labels = c.labels.unwrap_or_default();
            let compose_project = labels.get("com.docker.compose.project").cloned();

            let ports_summary = c
                .ports
                .unwrap_or_default()
                .into_iter()
                .filter_map(|p| {
                    p.public_port
                        .map(|pub_p| format!("{}:{}", pub_p, p.private_port))
                })
                .collect::<Vec<_>>()
                .join(", ");

            list.push(ContainerEntry {
                id,
                short_id,
                name,
                image: c.image.unwrap_or_default(),
                state: c.state.unwrap_or_else(|| "unknown".to_string()),
                status: c.status.unwrap_or_default(),
                compose_project,
                ports_summary,
            });
        }

        list.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(list)
    }

    pub async fn container_action(id: &str, action: &str) -> Result<()> {
        let docker = Self::connect()?;
        match action {
            "start" => {
                docker
                    .start_container(id, None::<StartContainerOptions<String>>)
                    .await?;
            }
            "stop" => {
                docker
                    .stop_container(id, Some(StopContainerOptions { t: 10 }))
                    .await?;
            }
            "restart" => {
                docker
                    .restart_container(id, Some(RestartContainerOptions { t: 10 }))
                    .await?;
            }
            other => return Err(anyhow!("Unknown action: {other}")),
        }
        Ok(())
    }

    pub fn spawn_logs(
        container_id: String,
        tx: mpsc::UnboundedSender<ContainerLogLine>,
    ) -> Result<JoinHandle<()>> {
        let docker = Self::connect()?;
        let handle = tokio::spawn(async move {
            let options = LogsOptions::<String> {
                follow: true,
                stdout: true,
                stderr: true,
                tail: "200".to_string(),
                timestamps: false,
                ..Default::default()
            };
            let mut stream = docker.logs(&container_id, Some(options));
            while let Some(item) = stream.next().await {
                match item {
                    Ok(log_out) => {
                        let (stream_name, bytes) = match log_out {
                            bollard::container::LogOutput::StdOut { message } => {
                                ("stdout".to_string(), message)
                            }
                            bollard::container::LogOutput::StdErr { message } => {
                                ("stderr".to_string(), message)
                            }
                            bollard::container::LogOutput::Console { message } => {
                                ("stdout".to_string(), message)
                            }
                            bollard::container::LogOutput::StdIn { message } => {
                                ("stdin".to_string(), message)
                            }
                        };
                        let text = String::from_utf8_lossy(&bytes);
                        for line in text.lines() {
                            if tx
                                .send(ContainerLogLine {
                                    stream: stream_name.clone(),
                                    line: line.to_string(),
                                    timestamp: Utc::now().format("%H:%M:%S").to_string(),
                                })
                                .is_err()
                            {
                                return;
                            }
                        }
                    }
                    Err(e) => {
                        let _ = tx.send(ContainerLogLine {
                            stream: "system".to_string(),
                            line: format!("[docker log error] {e}"),
                            timestamp: Utc::now().format("%H:%M:%S").to_string(),
                        });
                        break;
                    }
                }
            }
        });
        Ok(handle)
    }
}
