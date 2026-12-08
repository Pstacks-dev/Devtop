mod app;
mod docker;
mod features;
mod logs;
mod ports;
mod process;
mod ui;
mod updater;
mod speed;
mod tooling;

use anyhow::{anyhow, Result};
use app::{ActiveTab, App, BgEvent};
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use crossterm::execute;
use crossterm::terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen};
use ports::scan_ports_and_system;
use process::ProcessManager;
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;
use std::{env, io};
use std::time::Duration;
use tokio::sync::mpsc;

#[tokio::main]
async fn main() -> Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    if !(args.is_empty() || (args.len() == 1 && args[0] == "start")) {
        return run_command(&args).await;
    }

    run_dashboard().await
}

async fn run_dashboard() -> Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;
    let res = run_app(&mut terminal).await;
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    if let Err(err) = res { eprintln!("DevTop error: {err:?}"); }
    Ok(())
}

async fn run_command(args: &[String]) -> Result<()> {
    let command = args[0].to_lowercase();
    if command == "help" || command == "--help" || command == "-h" {
        println!("DevTop — local development process manager\n\nUSAGE:\n  devtop                 Open the interactive dashboard\n  devtop list             List listening ports and processes\n  devtop search <text>    Find a process, project, PID or port\n  devtop status           Show a short system status\n  devtop kill <port|pid>  Stop the process using a port or PID\n  devtop restart <port|pid> Restart the process using a port or PID\n  devtop docker [ps|start|stop|restart|logs] [container]  Manage containers\n  devtop logs <container>   Follow container output\n  devtop proxy [port]       Start local HTTP inspection proxy\n  devtop workspace          Compare local environment files\n  devtop git [log]          Inspect repository state\n  devtop clean [--apply]    Preview / remove build caches\n  devtop network [host]     Run DNS and local TCP checks\n  devtop speed [--quick]    Test internet latency, jitter, download and upload\n  devtop stack [up|config]  Run .devtop.toml services\n  devtop update              Check and install the latest DevTop release\n  devtop doctor [path]       Diagnose a project\n  devtop graph [path]        Map project manifests and components\n  devtop watch -- <command>  Rerun a command when files change\n  devtop worktree <action>   Manage Git worktrees\n  devtop build [command]     Run a project build\n  devtop test [command]      Run project tests\n  devtop deps [path]         Inspect top-level dependencies\n  devtop dns <hostname>      Inspect DNS resolution\n  devtop cert <hostname>     Inspect TLS certificate details\n  devtop health <url...>     Check HTTP services once\n  devtop monitor <url...>    Monitor HTTP services continuously\n  devtop resources           Show system and process resource usage\n  devtop db <host:port...>   Check database TCP availability\n  devtop api <method> <url>  Inspect an HTTP API response\n  devtop errors [path]       Scan log files for errors\n  devtop plugin <list|run>   Discover or run local plugins\n  devtop task <list|run>     Run configured task workflows\n  devtop cache               Inspect package cache locations\n  devtop help               Show this help");
        return Ok(());
    }

    if command == "update" { return updater::update().await; }
    let tooling_commands = ["doctor", "graph", "watch", "worktree", "build", "test", "deps", "dns", "cert", "health", "monitor", "resources", "db", "api", "errors", "plugin", "task", "cache"];
    if tooling_commands.contains(&command.as_str()) {
        let mut forwarded = vec![command.clone()];
        forwarded.extend_from_slice(&args[1..]);
        return tooling::run(&forwarded).await;
    }

    let manager = ProcessManager::new();
    let managed = manager.managed_pids().await;
    let (mut entries, system) = scan_ports_and_system(&managed).await?;
    match command.as_str() {
        "docker" => return features::docker(&args[1..]).await,
        "logs" => {
            if args.len() == 1 { return run_dashboard().await; }
            if args.get(1).map(String::as_str) == Some("--container") {
                let id = args.get(2).ok_or_else(|| anyhow!("Usage: devtop logs --container <name-or-id>"))?;
                return features::docker(&["logs".to_string(), id.clone()]).await;
            }
            if let Some(id) = args.get(1) {
                return features::docker(&["logs".to_string(), id.clone()]).await;
            }
            return Err(anyhow!("Use 'devtop logs <container-name-or-id>' for Docker logs. External process stdout cannot be recovered unless DevTop launched the process."));
        }
        "proxy" => {
            let port = args.get(1).and_then(|v| v.parse::<u16>().ok()).unwrap_or(8899);
            return features::proxy(port).await;
        }
        "workspace" => {
            let root = args.get(1).map(std::path::PathBuf::from).unwrap_or(env::current_dir()?);
            return features::workspace(&root).await;
        }
        "git" => return features::git(&args[1..]).await,
        "clean" => {
            let apply = args.iter().any(|a| a == "--apply");
            return features::clean(&env::current_dir()?, apply).await;
        }
        "network" => return features::network(&args[1..]).await,
        "speed" => return speed::run(&args[1..]).await,
        "stack" => {
            let action = args.get(1).map(String::as_str).unwrap_or("config");
            return features::stack(&env::current_dir()?, action).await;
        }
        "list" | "ls" | "ports" => {
            if entries.is_empty() { println!("No listening processes found."); }
            for p in entries {
                println!(":{:<6} {:<24} PID {:<8} {:>5.1}% CPU  {:>4.0} MB  {}",
                    p.port, p.project_name.as_deref().unwrap_or(&p.process_name), p.pid,
                    p.cpu_percent, p.memory_bytes as f64 / 1_048_576.0, p.protocol);
            }
        }
        "search" | "find" => {
            let query = args.get(1).ok_or_else(|| anyhow!("Tell me what to search for. Example: devtop search node"))?.to_lowercase();
            entries.retain(|p| p.display_label.to_lowercase().contains(&query)
                || p.process_name.to_lowercase().contains(&query)
                || p.project_name.as_deref().unwrap_or("").to_lowercase().contains(&query)
                || p.port.to_string() == query || p.pid.to_string() == query);
            if entries.is_empty() { println!("No process matched '{query}'."); }
            for p in entries { println!(":{}  {}  (PID {})", p.port, p.display_label, p.pid); }
        }
        "status" => {
            println!("DevTop status\nCPU: {:.1}%\nMemory: {:.1} / {:.1} GB\nListening processes: {}",
                system.cpu_percent, system.mem_used_bytes as f64 / 1_073_741_824.0,
                system.mem_total_bytes as f64 / 1_073_741_824.0, entries.len());
        }
        "kill" | "restart" => {
            let target = args.get(1).ok_or_else(|| anyhow!("Choose a port or PID. Example: devtop {} 3000", command))?;
            let number: u32 = target.trim_start_matches(':').parse()
                .map_err(|_| anyhow!("'{target}' is not a valid port or PID."))?;
            let entry = entries.iter().find(|p| p.port as u32 == number || p.pid == number)
                .ok_or_else(|| anyhow!("No listening process found for '{target}'."))?.clone();
            println!("{} — {} (port {}, PID {})",
                if command == "kill" { "Stopping" } else { "Restarting" },
                entry.display_label, entry.port, entry.pid);
            if command == "kill" {
                manager.kill_process(entry.pid, false).await?;
                println!("Process stopped.");
            } else {
                let new_pid = manager.restart_process(entry.pid).await?;
                println!("Process restarted. New PID: {new_pid}");
            }
        }
        _ => return Err(anyhow!("Unknown command '{command}'. Run 'devtop help' to see commands.")),
    }
    Ok(())
}

async fn run_app(terminal: &mut Terminal<CrosstermBackend<io::Stdout>>) -> Result<()> {
    let (bg_tx, mut bg_rx) = mpsc::unbounded_channel::<BgEvent>();
    let mut app = App::new(bg_tx);
    app.trigger_refresh();
    let mut refresh_interval = tokio::time::interval(Duration::from_millis(2500));
    loop {
        app.log_tailer.drain();
        while let Ok(ev) = bg_rx.try_recv() { app.handle_bg_event(ev); }
        terminal.draw(|f| ui::render(f, &mut app))?;
        if app.should_quit { app.log_tailer.stop(); break; }
        if event::poll(Duration::from_millis(50))? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press { handle_key(&mut app, key.code, key.modifiers).await; }
            }
        }
        tokio::select! { _ = refresh_interval.tick() => app.trigger_refresh(), else => {} }
    }
    Ok(())
}

async fn handle_key(app: &mut App, code: KeyCode, modifiers: KeyModifiers) {
    if modifiers.contains(KeyModifiers::CONTROL) && code == KeyCode::Char('c') { app.should_quit = true; return; }
    if app.search_mode {
        match code {
            KeyCode::Esc => { app.search_mode = false; app.search_query.clear(); }
            KeyCode::Enter => app.search_mode = false,
            KeyCode::Backspace => { app.search_query.pop(); }
            KeyCode::Char(c) => app.search_query.push(c),
            _ => {}
        }
        return;
    }
    match code {
        KeyCode::Char('q') => app.should_quit = true,
        KeyCode::Esc => {
            if !app.search_query.is_empty() { app.search_query.clear(); }
            else if app.log_tailer.open { app.log_tailer.open = false; app.log_tailer.stop(); }
        }
        KeyCode::Tab => app.tab = app.tab.next(),
        KeyCode::Char('1') => app.tab = ActiveTab::Ports,
        KeyCode::Char('2') => app.tab = ActiveTab::Docker,
        KeyCode::Char('3') => app.tab = ActiveTab::Proxy,
        KeyCode::Char('4') => app.tab = ActiveTab::Workspace,
        KeyCode::Char('5') => app.tab = ActiveTab::Network,
        KeyCode::Char('j') | KeyCode::Down => app.move_down(),
        KeyCode::Char('k') | KeyCode::Up => app.move_up(),
        KeyCode::Char('/') => app.search_mode = true,
        KeyCode::Char('R') => { app.set_status("Refreshing...".to_string(), false); app.trigger_refresh(); }
        KeyCode::Char('l') => app.toggle_or_tail_logs(false).await,
        KeyCode::Enter => app.toggle_or_tail_logs(true).await,
        KeyCode::Char('r') => app.restart_selected(),
        KeyCode::Char('x') => app.kill_selected(false),
        KeyCode::Char('X') => app.kill_selected(true),
        KeyCode::Char('s') => app.toggle_container_selected(),
        _ => {}
    }
}
