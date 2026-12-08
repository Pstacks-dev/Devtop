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

