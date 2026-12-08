use anyhow::{anyhow, Context, Result};
use std::{collections::{BTreeMap, BTreeSet}, fs, path::{Path, PathBuf}, process::Stdio, time::Instant};
use tokio::{io::{AsyncReadExt, AsyncWriteExt}, net::{TcpListener, TcpStream}, process::Command, time::{timeout, Duration}};

pub async fn git(args: &[String]) -> Result<()> {
    let cwd = std::env::current_dir()?;
    let output = Command::new("git").arg("-C").arg(&cwd).args(["status", "--short", "--branch"]).output().await
        .context("Git is not installed or is not on PATH")?;
    if !output.status.success() { return Err(anyhow!("Not inside a Git repository (or Git returned an error).")); }
    print!("{}", String::from_utf8_lossy(&output.stdout));
    let branch = Command::new("git").arg("-C").arg(&cwd).args(["branch", "--show-current"]).output().await?;
    let branch = String::from_utf8_lossy(&branch.stdout).trim().to_string();
    let upstream = Command::new("git").arg("-C").arg(&cwd).args(["rev-list", "--left-right", "--count", "@{upstream}...HEAD"]).output().await;
    match upstream {
        Ok(o) if o.status.success() => {
            let counts = String::from_utf8_lossy(&o.stdout);
            let mut n = counts.split_whitespace();
            println!("Branch: {} | behind: {} | ahead: {}", branch, n.next().unwrap_or("?"), n.next().unwrap_or("?"));
        }
        _ => println!("Branch: {} | no upstream configured", if branch.is_empty() { "(detached HEAD)" } else { &branch }),
    }
    if args.first().map(String::as_str) == Some("log") {
        let log = Command::new("git").arg("-C").arg(&cwd).args(["log", "-8", "--oneline", "--decorate"]).output().await?;
        print!("{}", String::from_utf8_lossy(&log.stdout));
    }
    Ok(())
}

pub async fn docker(args: &[String]) -> Result<()> {
    if args.is_empty() || args[0] == "ps" || args[0] == "list" {
        let items = crate::docker::DockerClient::list_containers().await?;
        if items.is_empty() { println!("No containers found."); }
        for c in items { println!("{:<22} {:<26} {:<10} {:<22} {}", c.name, c.image, c.state, c.status, c.ports_summary); }
        return Ok(());
    }
    let action = args[0].as_str();
    let id = args.get(1).ok_or_else(|| anyhow!("Usage: devtop docker <start|stop|restart|logs> <container>"))?;
    if action == "logs" {
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let handle = crate::docker::DockerClient::spawn_logs(id.clone(), tx)?;
        tokio::select! {
            _ = tokio::signal::ctrl_c() => { handle.abort(); }
            _ = async { while let Some(line) = rx.recv().await { println!("[{}] {}", line.stream, line.line); } } => {}
        }
        return Ok(());
    }
    crate::docker::DockerClient::container_action(id, action).await?;
    println!("Container {id}: {action} complete.");
    Ok(())
}

pub async fn workspace(root: &Path) -> Result<()> {
    let mut files = Vec::new();
    for name in [".env", ".env.local", ".env.development", ".env.production", ".env.example", ".env.template"] {
        let p = root.join(name);
        if p.is_file() { files.push((name, fs::read_to_string(&p).unwrap_or_default())); }
    }
    if files.is_empty() { println!("No common .env files found in {}.", root.display()); return Ok(()); }
    let mut parsed: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (name, body) in &files {
        for line in body.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') { continue; }
            if let Some((key, _)) = line.split_once('=') {
                parsed.entry((*name).to_string()).or_default().insert(key.trim().to_string());
            }
        }
    }
    println!("Environment files in {}:", root.display());
    for (name, _) in &files { println!("  {name}"); }
    if let Some((_, template)) = parsed.iter().find(|(name, _)| name.ends_with(".example") || name.ends_with(".template")) {
        for (name, actual) in &parsed {
            if name.ends_with(".example") || name.ends_with(".template") { continue; }
            let missing = template.difference(actual).cloned().collect::<Vec<_>>();
            let extra = actual.difference(template).cloned().collect::<Vec<_>>();
            if !missing.is_empty() { println!("MISSING in {name}: {}", missing.join(", ")); }
            if !extra.is_empty() { println!("EXTRA in {name}: {}", extra.join(", ")); }
            if missing.is_empty() && extra.is_empty() { println!("OK {name}: keys match template"); }
        }
    } else {
        println!("No .env.example or .env.template baseline found; showing duplicate-key collisions only.");
        let mut seen: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for (name, keys) in &parsed { for key in keys { seen.entry(key.clone()).or_default().push(name.clone()); } }
        for (key, names) in seen { if names.len() > 1 { println!("SHARED KEY {key}: {}", names.join(", ")); } }
    }


    Ok(())
}

fn walk_build_dirs(dir: &Path, depth: usize, found: &mut Vec<(PathBuf, u64)>) -> Result<()> {
    if depth > 5 { return Ok(()); }
    let entries = match fs::read_dir(dir) { Ok(e) => e, Err(_) => return Ok(()) };
    for entry in entries.flatten() {
        let path = entry.path();
        let ty = match entry.file_type() { Ok(t) => t, Err(_) => continue };
        if ty.is_symlink() || !ty.is_dir() { continue; }
        let name = entry.file_name().to_string_lossy().to_string();
        if ["node_modules", "target", ".next", "dist", "build", ".turbo", ".cache"].contains(&name.as_str()) {
            found.push((path.clone(), directory_size(&path)));
        } else if ![".git", ".venv", "venv"].contains(&name.as_str()) {
            walk_build_dirs(&path, depth + 1, found)?;
        }
    }
    Ok(())
}
fn directory_size(path: &Path) -> u64 {
    let mut total = 0;
    let mut stack = vec![path.to_path_buf()];
    while let Some(dir) = stack.pop() {
        if let Ok(entries) = fs::read_dir(dir) {
            for e in entries.flatten() {
                if let Ok(t) = e.file_type() {
                    if t.is_symlink() { continue; }
                    if t.is_dir() { stack.push(e.path()); }
                    else if t.is_file() { total += e.metadata().map(|m| m.len()).unwrap_or(0); }
                }
            }
        }
    }
    total
}
pub async fn clean(root: &Path, apply: bool) -> Result<()> {
    let mut found = Vec::new(); walk_build_dirs(root, 0, &mut found)?;
    found.sort_by_key(|(_,s)| std::cmp::Reverse(*s));
    if found.is_empty() { println!("No known build caches found."); return Ok(()); }
    let total: u64 = found.iter().map(|(_,s)| *s).sum();
    for (p,s) in &found { println!("{:>8.1} MB  {}", *s as f64 / 1_048_576.0, p.display()); }
    println!("Total reclaimable: {:.1} MB", total as f64 / 1_048_576.0);
    if apply {
        for (p,_) in &found { fs::remove_dir_all(p).with_context(|| format!("Could not remove {}", p.display()))?; }
        println!("Removed {} build/cache directories.", found.len());
    } else { println!("Preview only. Run 'devtop clean --apply' to delete these directories."); }
    Ok(())
}

pub async fn network(args: &[String]) -> Result<()> {
    let host = args.first().map(String::as_str).unwrap_or("localhost");
    let start = Instant::now();
    let resolved = timeout(Duration::from_secs(5), tokio::net::lookup_host((host, 80))).await
        .map_err(|_| anyhow!("DNS lookup timed out for {host}"))??.collect::<Vec<_>>();
    println!("DNS: {host} resolved in {:.1} ms", start.elapsed().as_secs_f64()*1000.0);
    if resolved.is_empty() { println!("No addresses returned."); }
    for addr in resolved { println!("  {addr}"); }
    if host == "localhost" {
        println!("Local TCP checks:");
        for port in [3000, 4000, 5000, 8000, 8080, 8899] {
            match timeout(Duration::from_millis(300), TcpStream::connect(("127.0.0.1", port))).await {
                Ok(Ok(_)) => println!("  :{port} reachable"),
                _ => println!("  :{port} closed"),
            }
        }
    }
    Ok(())
}

#[derive(serde::Deserialize)]
struct StackConfig { services: BTreeMap<String, StackService> }
#[derive(serde::Deserialize)]
struct StackService { command: String, #[serde(default)] dir: Option<String>, #[serde(default)] env: BTreeMap<String,String> }
pub async fn stack(root: &Path, action: &str) -> Result<()> {
    let config_path = root.join(".devtop.toml");
    let body = fs::read_to_string(&config_path).with_context(|| format!("Missing {}. Example: [services.web] command = \"npm run dev\"", config_path.display()))?;
    let cfg: StackConfig = toml::from_str(&body).context("Invalid .devtop.toml; expected [services.<name>] sections with command = ...")?;
    if cfg.services.is_empty() { return Err(anyhow!("No services configured.")); }
    if action == "config" { for (n,s) in cfg.services { println!("{n}: {} (dir: {})", s.command, s.dir.unwrap_or_else(|| ".".into())); } return Ok(()); }
    if action != "up" { return Err(anyhow!("Usage: devtop stack [up|config]")); }
    let mut children = Vec::new();
    for (name, service) in cfg.services {
        let dir = root.join(service.dir.unwrap_or_else(|| ".".into()));
        if !dir.is_dir() { return Err(anyhow!("Service {name}: directory {} does not exist", dir.display())); }
        #[cfg(windows)] let mut cmd = { let mut c=Command::new("cmd"); c.args(["/C", &service.command]); c };
        #[cfg(not(windows))] let mut cmd = { let mut c=Command::new("sh"); c.args(["-lc", &service.command]); c };
        cmd.current_dir(&dir).envs(&service.env).stdin(Stdio::null());
        let child = cmd.spawn().with_context(|| format!("Could not start service {name}"))?;
        println!("Started {name} (PID {}) — {}", child.id().unwrap_or(0), service.command);
        children.push((name, child));
    }
    println!("Stack running. Press Ctrl+C to stop all services.");
    tokio::select! {
        _ = tokio::signal::ctrl_c() => println!("Stopping stack..."),
        _ = async { for (name, child) in &mut children { let _ = child.wait().await; println!("Service {name} exited."); } } => {}
    }
    for (_, child) in &mut children { let _ = child.kill().await; }
    Ok(())
}

// HTTP requests are inspected; HTTPS CONNECT traffic is tunneled without TLS decryption.
pub async fn proxy(port: u16) -> Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", port)).await?;
    println!("DevTop HTTP proxy listening at 127.0.0.1:{port}. Configure your client to use this proxy. Ctrl+C stops it.");
    loop {
        tokio::select! {
            _ = tokio::signal::ctrl_c() => break,
            accepted = listener.accept() => {
                let (stream, peer) = accepted?;
                tokio::spawn(async move { if let Err(e) = proxy_connection(stream).await { eprintln!("[proxy] {peer}: {e}"); } });
            }
        }
    }
    Ok(())
}
async fn proxy_connection(mut client: TcpStream) -> Result<()> {
    let mut head = Vec::new(); let mut byte = [0u8;1];
    while head.len() < 32*1024 {
        if client.read_exact(&mut byte).await.is_err() { return Ok(()); }
        head.push(byte[0]);
        if head.ends_with(b"\r\n\r\n") { break; }
    }
    let text = String::from_utf8_lossy(&head);
    let first = text.lines().next().unwrap_or("");
    let mut parts = first.split_whitespace();
    let method = parts.next().unwrap_or("");
    let target = parts.next().unwrap_or("");
    if method.eq_ignore_ascii_case("CONNECT") {
        let mut upstream = TcpStream::connect(target).await?;
        client.write_all(b"HTTP/1.1 200 Connection Established\r\n\r\n").await?;
        let _ = tokio::io::copy_bidirectional(&mut client, &mut upstream).await?;
        println!("CONNECT {target} [TLS tunnel; payload not inspected]");
        return Ok(());
    }
    let host = text.lines().find_map(|l| l.split_once(':').filter(|(k,_)| k.eq_ignore_ascii_case("host")).map(|(_,v)| v.trim().to_string()))
        .or_else(|| target.strip_prefix("http://").and_then(|s| s.split('/').next()).map(str::to_string))
        .ok_or_else(|| anyhow!("HTTP request did not include a Host header"))?;
    let (hostname, port) = host.rsplit_once(':').and_then(|(h,p)| p.parse::<u16>().ok().map(|p|(h,p))).unwrap_or((&host,80));
    let content_length = text.lines().find_map(|line| line.split_once(':')
        .filter(|(k,_)| k.eq_ignore_ascii_case("content-length"))
        .and_then(|(_,v)| v.trim().parse::<usize>().ok())).unwrap_or(0);
    if content_length > 16 * 1024 * 1024 {
        return Err(anyhow!("Request body exceeds the proxy's 16 MB inspection limit."));
    }
    let mut request_body = vec![0u8; content_length];
    if content_length > 0 { client.read_exact(&mut request_body).await?; }
    let started = Instant::now();
    let mut upstream = TcpStream::connect((hostname,port)).await?;
    upstream.write_all(&head).await?;
    if !request_body.is_empty() { upstream.write_all(&request_body).await?; }
    let mut response_head = Vec::new(); let mut b=[0u8;1];
    while response_head.len() < 32*1024 {
        if upstream.read_exact(&mut b).await.is_err() { break; }
        response_head.push(b[0]);
        if response_head.ends_with(b"\r\n\r\n") { break; }
    }
    client.write_all(&response_head).await?;
    let response = String::from_utf8_lossy(&response_head);
    let status = response.lines().next().unwrap_or("unknown status");
    println!("{method} {target} -> {status} ({:.1} ms)", started.elapsed().as_secs_f64()*1000.0);
    let _ = tokio::io::copy_bidirectional(&mut client, &mut upstream).await;
    Ok(())
}
