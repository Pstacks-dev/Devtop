use anyhow::{anyhow, Context, Result};
use chrono::Utc;
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::Arc;
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, Signal, System, UpdateKind};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;
use tokio::sync::{broadcast, Mutex};
use tokio::time::{sleep, Duration};

#[derive(Debug, Clone)]
pub struct ProcessLogLine {
    pub stream: String,
    pub line: String,
    pub timestamp: String,
}

pub struct ManagedProcess {
    pub buffer: Arc<Mutex<VecDeque<ProcessLogLine>>>,
    pub tx: broadcast::Sender<ProcessLogLine>,
}

#[derive(Clone)]
pub struct ProcessManager {
    managed: Arc<Mutex<HashMap<u32, ManagedProcess>>>,
}

impl ProcessManager {
    pub fn new() -> Self {
        Self {
            managed: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub async fn managed_pids(&self) -> HashSet<u32> {
        self.managed.lock().await.keys().copied().collect()
    }

    pub async fn subscribe_logs(
        &self,
        pid: u32,
        tail: usize,
    ) -> Option<(Vec<ProcessLogLine>, broadcast::Receiver<ProcessLogLine>)> {
        let guard = self.managed.lock().await;
        let entry = guard.get(&pid)?;
        let rx = entry.tx.subscribe();
        let buf = entry.buffer.lock().await;
        let skip = buf.len().saturating_sub(tail);
        let history = buf.iter().skip(skip).cloned().collect();
        Some((history, rx))
    }

    pub async fn kill_process(&self, pid: u32, force: bool) -> Result<()> {
        let sig = if force { Signal::Kill } else { Signal::Term };
        let mut sys = System::new();
        sys.refresh_processes_specifics(
            ProcessesToUpdate::Some(&[Pid::from_u32(pid)]),
            true,
            ProcessRefreshKind::nothing(),
        );

        let proc = sys
            .process(Pid::from_u32(pid))
            .ok_or_else(|| anyhow!("PID {} not found", pid))?;

        let sent = proc.kill_with(sig).unwrap_or_else(|| proc.kill());
        if !sent {
            return Err(anyhow!("Failed to send signal to PID {}", pid));
        }

        for _ in 0..20 {
            sleep(Duration::from_millis(100)).await;
            sys.refresh_processes_specifics(
                ProcessesToUpdate::Some(&[Pid::from_u32(pid)]),
                true,
                ProcessRefreshKind::nothing(),
            );
            if sys.process(Pid::from_u32(pid)).is_none() {
                self.managed.lock().await.remove(&pid);
                return Ok(());
            }
        }

        Err(anyhow!("PID {} did not terminate in time", pid))
    }

    pub async fn restart_process(&self, pid: u32) -> Result<u32> {
        let mut sys = System::new();
        sys.refresh_processes_specifics(
            ProcessesToUpdate::Some(&[Pid::from_u32(pid)]),
            true,
            ProcessRefreshKind::nothing()
                .with_cmd(UpdateKind::Always)
                .with_cwd(UpdateKind::Always)
                .with_exe(UpdateKind::Always)
                .with_environ(UpdateKind::Always),
        );

        let proc = sys
            .process(Pid::from_u32(pid))
            .ok_or_else(|| anyhow!("PID {} not found", pid))?;

        let mut cmd_parts: Vec<String> = proc
            .cmd()
            .iter()
            .map(|s| s.to_string_lossy().to_string())
            .collect();

        if cmd_parts.is_empty() {
            if let Some(exe) = proc.exe() {
                cmd_parts.push(exe.to_string_lossy().to_string());
            } else {
                return Err(anyhow!("Cannot restart PID {}: empty command", pid));
            }
        }

        let cwd: Option<PathBuf> = proc.cwd().map(|p| p.to_path_buf());
        let mut env_map: HashMap<String, String> = HashMap::new();
        for entry in proc.environ() {
            let s = entry.to_string_lossy();
            if let Some((k, v)) = s.split_once('=') {
                if !k.is_empty() {
                    env_map.insert(k.to_string(), v.to_string());
                }
            }
        }

        // Cleanly terminate old process
        let _ = proc.kill_with(Signal::Term).unwrap_or_else(|| proc.kill());
        let mut exited = false;
        for _ in 0..20 {
            sleep(Duration::from_millis(100)).await;
            sys.refresh_processes_specifics(
                ProcessesToUpdate::Some(&[Pid::from_u32(pid)]),
                true,
                ProcessRefreshKind::nothing(),
            );
            if sys.process(Pid::from_u32(pid)).is_none() {
                exited = true;
                break;
            }
        }
        if !exited {
            if let Some(p) = sys.process(Pid::from_u32(pid)) {
                let _ = p.kill_with(Signal::Kill).unwrap_or_else(|| p.kill());
                sleep(Duration::from_millis(250)).await;
            }
        }
        self.managed.lock().await.remove(&pid);

        let mut command = Command::new(&cmd_parts[0]);
        command.args(&cmd_parts[1..]);
        if let Some(ref dir) = cwd {
            command.current_dir(dir);
        }
        if !env_map.is_empty() {
            command.env_clear();
            command.envs(&env_map);
        }
        command
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());

        let mut child = command
            .spawn()
            .with_context(|| format!("Failed to respawn {:?}", cmd_parts))?;

        let new_pid = child
            .id()
            .ok_or_else(|| anyhow!("Respawned process exited immediately"))?;

        let buffer = Arc::new(Mutex::new(VecDeque::with_capacity(1000)));
        let (tx, _) = broadcast::channel(512);

        let stdout = child.stdout.take();
        let stderr = child.stderr.take();

        {
            let mut guard = self.managed.lock().await;
            guard.insert(new_pid, ManagedProcess {
                buffer: Arc::clone(&buffer),
                tx: tx.clone(),
            });
        }

        if let Some(out) = stdout {
            spawn_pipe_reader("stdout", out, Arc::clone(&buffer), tx.clone());
        }
        if let Some(err) = stderr {
            spawn_pipe_reader("stderr", err, Arc::clone(&buffer), tx.clone());
        }

        let managed_ref = Arc::clone(&self.managed);
        tokio::spawn(async move {
            let _ = child.wait().await;
            let _ = tx.send(ProcessLogLine {
                stream: "system".to_string(),
                line: format!("[devtop] Managed process {} exited", new_pid),
                timestamp: Utc::now().format("%H:%M:%S").to_string(),
            });
            managed_ref.lock().await.remove(&new_pid);
        });

        Ok(new_pid)
    }
}

fn spawn_pipe_reader<R>(
    stream_name: &'static str,
    reader: R,
    buffer: Arc<Mutex<VecDeque<ProcessLogLine>>>,
    tx: broadcast::Sender<ProcessLogLine>,
) where
    R: tokio::io::AsyncRead + Unpin + Send + 'static,
{
    tokio::spawn(async move {
        let mut lines = BufReader::new(reader).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            let entry = ProcessLogLine {
                stream: stream_name.to_string(),
                line,
                timestamp: Utc::now().format("%H:%M:%S").to_string(),
            };
            {
                let mut buf = buffer.lock().await;
                if buf.len() >= 1000 {
                    buf.pop_front();
                }
                buf.push_back(entry.clone());
            }
            let _ = tx.send(entry);
        }
    });
}
