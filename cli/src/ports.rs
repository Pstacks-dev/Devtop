use anyhow::Result;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};
use tokio::process::Command;

#[derive(Debug, Clone)]
pub struct PortEntry {
    pub pid: u32,
    pub port: u16,
    pub protocol: String,
    pub local_addr: String,
    pub process_name: String,
    pub project_name: Option<String>,
    pub project_type: String,
    pub display_label: String,
    pub cpu_percent: f32,
    pub memory_bytes: u64,
    pub cwd: Option<String>,
    pub cmd: Vec<String>,
    pub managed: bool,
}

#[derive(Debug, Clone, Default)]
pub struct SystemSnapshot {
    pub cpu_percent: f32,
    pub mem_used_bytes: u64,
    pub mem_total_bytes: u64,
}

#[derive(Debug, Clone)]
struct RawSocket {
    protocol: String,
    local_addr: String,
    port: u16,
    pid: u32,
}

#[derive(Debug, Clone)]
struct ProjectMeta {
    name: String,
    kind: String,
}

pub async fn scan_ports_and_system(
    managed_pids: &HashSet<u32>,
) -> Result<(Vec<PortEntry>, SystemSnapshot)> {
    let raw_sockets = scan_os_sockets().await?;

    let mut sys = System::new();
    sys.refresh_memory();
    sys.refresh_cpu_usage();
    sys.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing()
            .with_cpu()
            .with_memory()
            .with_cmd(UpdateKind::OnlyIfNotSet)
            .with_cwd(UpdateKind::OnlyIfNotSet)
            .with_exe(UpdateKind::OnlyIfNotSet),
    );

    let snapshot = SystemSnapshot {
        cpu_percent: sys.global_cpu_usage(),
        mem_used_bytes: sys.used_memory(),
        mem_total_bytes: sys.total_memory(),
    };

    let mut seen: HashSet<(u32, u16, String)> = HashSet::new();
    let mut cache: HashMap<PathBuf, Option<ProjectMeta>> = HashMap::new();
    let mut entries = Vec::new();

    for sock in raw_sockets {
        if !seen.insert((sock.pid, sock.port, sock.protocol.clone())) {
            continue;
        }

        let proc_opt = sys.process(Pid::from_u32(sock.pid));
        let (process_name, cpu_percent, memory_bytes, cwd_path, exe_path, cmd) = match proc_opt {
            Some(p) => (
                p.name().to_string_lossy().to_string(),
                p.cpu_usage(),
                p.memory(),
                p.cwd().map(|c| c.to_path_buf()),
                p.exe().map(|e| e.to_path_buf()),
                p.cmd()
                    .iter()
                    .map(|s| s.to_string_lossy().to_string())
                    .collect::<Vec<_>>(),
            ),
            None => (
                format!("pid-{}", sock.pid),
                0.0,
                0,
                None,
                None,
                Vec::new(),
            ),
        };

        let search_dir = cwd_path
            .clone()
            .or_else(|| exe_path.as_ref().and_then(|e| e.parent().map(|p| p.to_path_buf())));

        let meta = if let Some(dir) = search_dir {
            if let Some(cached) = cache.get(&dir) {
                cached.clone()
            } else {
                let detected = detect_project_upwards(&dir);
                cache.insert(dir, detected.clone());
                detected
            }
        } else {
            None
        };

        let (project_name, project_type) = match meta {
            Some(m) => (Some(m.name), m.kind),
            None => (None, "sys".to_string()),
        };

        let base = project_name.as_deref().unwrap_or(&process_name);
        let display_label = format!("{} (:{} )", base, sock.port).replace(" )", ")");

        entries.push(PortEntry {
            pid: sock.pid,
            port: sock.port,
            protocol: sock.protocol,
            local_addr: sock.local_addr,
            process_name,
            project_name,
            project_type,
            display_label,
            cpu_percent,
            memory_bytes,
            cwd: cwd_path.map(|p| p.to_string_lossy().to_string()),
            cmd,
            managed: managed_pids.contains(&sock.pid),
        });
    }

    entries.sort_by(|a, b| a.port.cmp(&b.port).then(a.pid.cmp(&b.pid)));
    Ok((entries, snapshot))
}

async fn scan_os_sockets() -> Result<Vec<RawSocket>> {
    #[cfg(target_os = "windows")]
    {
        scan_windows_netstat().await
    }
    #[cfg(not(target_os = "windows"))]
    {
        scan_unix_sockets().await
    }
}

#[cfg(target_os = "windows")]
async fn scan_windows_netstat() -> Result<Vec<RawSocket>> {
    let output = Command::new("netstat").args(["-ano"]).output().await?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut sockets = Vec::new();

    for line in stdout.lines() {
        let trimmed = line.trim();
        if !trimmed.starts_with("TCP") && !trimmed.starts_with("UDP") {
            continue;
        }
        let parts: Vec<&str> = trimmed.split_whitespace().collect();
        match parts.first().copied() {
            Some("TCP") if parts.len() >= 5 => {
                if !parts[3].eq_ignore_ascii_case("LISTENING") {
                    continue;
                }
                if let (Some((addr, port)), Ok(pid)) =
                    (split_addr_port(parts[1]), parts[4].parse::<u32>())
                {
                    if pid > 0 {
                        sockets.push(RawSocket {
                            protocol: "TCP".to_string(),
                            local_addr: addr,
                            port,
                            pid,
                        });
                    }
                }
            }
            Some("UDP") if parts.len() >= 4 => {
                if let (Some((addr, port)), Ok(pid)) =
                    (split_addr_port(parts[1]), parts[3].parse::<u32>())
                {
                    if pid > 0 {
                        sockets.push(RawSocket {
                            protocol: "UDP".to_string(),
                            local_addr: addr,
                            port,
                            pid,
                        });
                    }
                }
            }
            _ => {}
        }
    }
    Ok(sockets)
}

#[cfg(not(target_os = "windows"))]
async fn scan_unix_sockets() -> Result<Vec<RawSocket>> {
    if let Ok(output) = Command::new("lsof")
        .args(["-nP", "-iTCP", "-sTCP:LISTEN", "-F", "pcn"])
        .output()
        .await
    {
        if output.status.success() {
            let stdout = String::from_utf8_lossy(&output.stdout);
            let mut sockets = Vec::new();
            let mut current_pid: Option<u32> = None;
            for line in stdout.lines() {
                if let Some(pid_str) = line.strip_prefix('p') {
                    current_pid = pid_str.parse::<u32>().ok();
                } else if let Some(name) = line.strip_prefix('n') {
                    if let Some(pid) = current_pid {
                        if let Some((addr, port)) = split_addr_port(name) {
                            sockets.push(RawSocket {
                                protocol: "TCP".to_string(),
                                local_addr: addr,
                                port,
                                pid,
                            });
                        }
                    }
                }
            }
            return Ok(sockets);
        }
    }

    let output = Command::new("ss").args(["-tulnp"]).output().await?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut sockets = Vec::new();
    for line in stdout.lines().skip(1) {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 6 {
            continue;
        }
        let proto = parts[0].to_uppercase();
        if let Some((addr, port)) = split_addr_port(parts[4]) {
            if let Some(pid_idx) = line.find("pid=") {
                let rest = &line[pid_idx + 4..];
                let pid_str: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
                if let Ok(pid) = pid_str.parse::<u32>() {
                    sockets.push(RawSocket {
                        protocol: if proto.starts_with("UDP") {
                            "UDP".to_string()
                        } else {
                            "TCP".to_string()
                        },
                        local_addr: addr,
                        port,
                        pid,
                    });
                }
            }
        }
    }
    Ok(sockets)
}

fn split_addr_port(raw: &str) -> Option<(String, u16)> {
    let idx = raw.rfind(':')?;
    let addr = raw[..idx].to_string();
    let port = raw[idx + 1..].parse::<u16>().ok()?;
    Some((addr, port))
}

fn detect_project_upwards(start: &Path) -> Option<ProjectMeta> {
    let mut current = Some(start);
    let mut depth = 0;

    while let Some(dir) = current {
        if depth > 8 {
            break;
        }
        depth += 1;

        let pkg_json = dir.join("package.json");
        if pkg_json.is_file() {
            if let Ok(content) = std::fs::read_to_string(&pkg_json) {
                if let Ok(val) = serde_json::from_str::<serde_json::Value>(&content) {
                    if let Some(name) = val.get("name").and_then(|v| v.as_str()) {
                        return Some(ProjectMeta {
                            name: name.to_string(),
                            kind: "node".to_string(),
                        });
                    }
                }
            }
        }

        let cargo_toml = dir.join("Cargo.toml");
        if cargo_toml.is_file() {
            if let Ok(content) = std::fs::read_to_string(&cargo_toml) {
                if let Ok(val) = toml::from_str::<toml::Value>(&content) {
                    if let Some(name) = val
                        .get("package")
                        .and_then(|p| p.get("name"))
                        .and_then(|n| n.as_str())
                    {
                        return Some(ProjectMeta {
                            name: name.to_string(),
                            kind: "rust".to_string(),
                        });
                    }
                }
            }
        }

        let go_mod = dir.join("go.mod");
        if go_mod.is_file() {
            if let Ok(content) = std::fs::read_to_string(&go_mod) {
                for line in content.lines() {
                    if let Some(mod_path) = line.trim().strip_prefix("module ") {
                        let mod_name = mod_path
                            .trim()
                            .rsplit('/')
                            .next()
                            .unwrap_or(mod_path.trim())
                            .to_string();
                        return Some(ProjectMeta {
                            name: mod_name,
                            kind: "go".to_string(),
                        });
                    }
                }
            }
        }

        let pyproject = dir.join("pyproject.toml");
        if pyproject.is_file() {
            if let Ok(content) = std::fs::read_to_string(&pyproject) {
                if let Ok(val) = toml::from_str::<toml::Value>(&content) {
                    let name = val
                        .get("project")
                        .and_then(|p| p.get("name"))
                        .and_then(|n| n.as_str())
                        .or_else(|| {
                            val.get("tool")
                                .and_then(|t| t.get("poetry"))
                                .and_then(|p| p.get("name"))
                                .and_then(|n| n.as_str())
                        });
                    if let Some(n) = name {
                        return Some(ProjectMeta {
                            name: n.to_string(),
                            kind: "python".to_string(),
                        });
                    }
                }
            }
        }

        current = dir.parent();
    }

    None
}
