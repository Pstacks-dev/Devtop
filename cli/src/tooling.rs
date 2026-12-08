use anyhow::{anyhow, Context, Result};
use std::{collections::hash_map::DefaultHasher, fs, hash::{Hash, Hasher}, path::{Path, PathBuf}, time::Duration};
use tokio::process::Command;

fn root_arg(args: &[String]) -> PathBuf {
    args.first().map(PathBuf::from).unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")))
}

pub async fn run(args: &[String]) -> Result<()> {
    let action = args.first().map(String::as_str).unwrap_or("help");
    match action {
        "doctor" => doctor(&root_arg(&args[1..])).await,
        "graph" => graph(&root_arg(&args[1..])),
        "watch" => watch(&args[1..]).await,
        "worktree" => worktree(&args[1..]).await,
        "build" => run_task("build", &args[1..]).await,
        "test" => run_task("test", &args[1..]).await,
        "deps" => dependencies(&args[1..]).await,
        "dns" => dns(args.get(1).map(String::as_str).unwrap_or("localhost")).await,
        "cert" => certificate(args.get(1).ok_or_else(|| anyhow!("Usage: devtop cert <hostname>"))?).await,
        "health" => health(&args[1..]).await,
        "monitor" => monitor(&args[1..]).await,
        "resources" => resources(),
        "db" => database_check(&args[1..]).await,
        "api" => api_inspect(&args[1..]).await,
        "plugin" => plugin(&args[1..]).await,
        "task" => task(&args[1..]).await,
        "errors" => error_scan(&root_arg(&args[1..])),
        "cache" => cache(&args[1..]).await,
        _ => {
            println!("DevTop tooling\n  devtop doctor [path]       Diagnose a project\n  devtop graph [path]        Show a project structure/dependency map\n  devtop watch -- <command>  Rerun a command when project files change\n  devtop worktree <list|add|remove> [args]\n  devtop build [command...]  Run the detected build task\n  devtop test [command...]   Run the detected test task\n  devtop deps [path]         Inspect top-level dependencies\n  devtop dns <hostname>      Inspect DNS resolution\n  devtop cert <hostname>     Inspect TLS certificate metadata\n  devtop health <url...>     Check HTTP endpoints once\n  devtop monitor <url...>    Monitor HTTP endpoints continuously\n  devtop resources           Show system and top-process usage\n  devtop db <host:port...>   Check database TCP availability\n  devtop api <method> <url>  Inspect an HTTP API response\n  devtop errors [path]       Scan local logs for error markers\n  devtop plugin <list|run>   Discover or run local plugins\n  devtop task <list|run>     Run configured task workflows\n  devtop cache               Inspect package cache locations");
            Ok(())
        }
    }
}

async fn doctor(root: &Path) -> Result<()> {
    if !root.is_dir() { return Err(anyhow!("Project directory does not exist: {}", root.display())); }
    println!("DevTop Project Doctor — {}\n", root.display());
    let mut warnings = 0usize;
    let checks = [
        (".git", "Git repository"),
        ("package.json", "Node.js project"),
        ("Cargo.toml", "Rust project"),
        ("pyproject.toml", "Python project"),
        ("go.mod", "Go project"),
        ("Dockerfile", "Docker build"),
        ("docker-compose.yml", "Docker Compose"),
        ("compose.yaml", "Docker Compose"),
        (".env.example", "Environment template"),
        ("README.md", "Project documentation"),
    ];
    for (file, label) in checks {
        if root.join(file).exists() { println!("  [ok] {label} ({file})"); }
    }
    if root.join("package.json").exists() {
        let manifest = fs::read_to_string(root.join("package.json")).unwrap_or_default();
        let parsed: serde_json::Value = serde_json::from_str(&manifest).unwrap_or_default();
        let scripts = parsed.get("scripts").and_then(|v| v.as_object());
        if let Some(scripts) = scripts {
            for task in ["build", "test", "lint"] {
                if scripts.contains_key(task) { println!("  [ok] npm script: {task}"); }
                else if task != "lint" { println!("  [warn] missing npm script: {task}"); warnings += 1; }
            }
        } else { println!("  [warn] package.json has no scripts object"); warnings += 1; }
        let lock = ["pnpm-lock.yaml", "package-lock.json", "yarn.lock"].iter().any(|p| root.join(p).exists());
        if lock { println!("  [ok] package lockfile found"); }
        else { println!("  [warn] no package lockfile found; installs may not be reproducible"); warnings += 1; }
        if root.join("node_modules").is_dir() { println!("  [ok] node_modules exists"); }
        else { println!("  [info] node_modules is absent (install dependencies before running)"); }
    }
    if root.join("Cargo.toml").exists() && !root.join("Cargo.lock").exists() {
        println!("  [info] Cargo.lock is absent (normal for some libraries)");
    }
    if root.join(".env").exists() && !root.join(".gitignore").exists() {
        println!("  [warn] .env exists but no .gitignore was found; check that secrets are not committed");
        warnings += 1;
    } else if root.join(".env").exists() {
        let ignore = fs::read_to_string(root.join(".gitignore")).unwrap_or_default();
        if !ignore.lines().any(|line| line.trim() == ".env" || line.trim() == ".env*") {
            println!("  [warn] .gitignore may not exclude .env; verify secret protection");
            warnings += 1;
        }
    }
    if root.join("package.json").exists() && root.join("pnpm-lock.yaml").exists() && root.join("package-lock.json").exists() {
        println!("  [warn] multiple package-manager lockfiles found; choose one package manager");
        warnings += 1;
    }
    println!("\n{} warning(s). Doctor only reads project metadata; it does not modify files.", warnings);
    Ok(())
}

fn graph(root: &Path) -> Result<()> {
    if !root.is_dir() { return Err(anyhow!("Project directory does not exist: {}", root.display())); }
    println!("Project map: {}\n", root.display());
    let candidates = [
        ("package.json", "Node.js manifest"),
        ("Cargo.toml", "Rust manifest"),
        ("go.mod", "Go module"),
        ("pyproject.toml", "Python project"),
        ("requirements.txt", "Python dependencies"),
        ("Dockerfile", "Container image"),
        ("docker-compose.yml", "Compose services"),
        ("compose.yaml", "Compose services"),
        ("Makefile", "Build targets"),
        (".devtop.toml", "DevTop service stack"),
    ];
    for (file, label) in candidates {
        if root.join(file).exists() { println!("├── {file}  [{label}]"); }
    }
    for dir in ["apps", "packages", "services", "src", "web", "api"] {
        if root.join(dir).is_dir() {
            println!("├── {dir}/");
            if let Ok(items) = fs::read_dir(root.join(dir)) {
                let mut names = items.flatten().map(|e| e.file_name().to_string_lossy().to_string()).collect::<Vec<_>>();
                names.sort();
                for name in names.into_iter().take(30) { println!("│   ├── {name}"); }
            }
        }
    }
    if root.join("package.json").exists() {
        let body = fs::read_to_string(root.join("package.json"))?;
        let json: serde_json::Value = serde_json::from_str(&body).unwrap_or_default();
        for section in ["dependencies", "devDependencies"] {
            if let Some(map) = json.get(section).and_then(|v| v.as_object()) {
                println!("└── {section} ({} packages)", map.len());
            }
        }
    }
    println!("\nNote: this is a local manifest-based overview, not runtime network tracing.");
    Ok(())
}

fn fingerprint(root: &Path) -> u64 {
    fn visit(path: &Path, depth: usize, h: &mut DefaultHasher) {
        if depth > 8 { return; }
        let Ok(entries) = fs::read_dir(path) else { return };
        let mut items = entries.flatten().collect::<Vec<_>>();
        items.sort_by_key(|e| e.file_name());
        for entry in items {
            let p = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();
            if [".git", "node_modules", "target", "dist", "build", ".next", ".cache"].contains(&name.as_str()) { continue; }
            name.hash(h);
            if let Ok(meta) = entry.metadata() {
                meta.len().hash(h);
                meta.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs()).hash(h);
                if meta.is_dir() { visit(&p, depth + 1, h); }
            }
        }
    }
    let mut h = DefaultHasher::new();
    visit(root, 0, &mut h);
    h.finish()
}

async fn watch(args: &[String]) -> Result<()> {
    let split = args.iter().position(|a| a == "--").ok_or_else(|| anyhow!("Usage: devtop watch -- <command> [args...]"))?;
    let command = args.get(split + 1).ok_or_else(|| anyhow!("Provide a command after --"))?;
    let command_args = &args[split + 2..];
    let root = std::env::current_dir()?;
    println!("Watching {}. Press Ctrl+C to stop.", root.display());
    let mut previous = fingerprint(&root);
    loop {
        tokio::time::sleep(Duration::from_secs(2)).await;
        let next = fingerprint(&root);
        if next != previous {
            previous = next;
            println!("\nChange detected — running command...");
            let status = Command::new(command).args(command_args).current_dir(&root).status().await
                .with_context(|| format!("Could not start {command}"))?;
            println!("Command exited with {status}");
        }
    }
}

async fn worktree(args: &[String]) -> Result<()> {
    let action = args.first().map(String::as_str).unwrap_or("list");
    let cwd = std::env::current_dir()?;
    let mut cmd = Command::new("git");
    cmd.arg("-C").arg(&cwd).arg("worktree");
    match action {
        "list" => { cmd.arg("list"); }
        "add" => {
            let path = args.get(1).ok_or_else(|| anyhow!("Usage: devtop worktree add <path> <branch>"))?;
            let branch = args.get(2).ok_or_else(|| anyhow!("Usage: devtop worktree add <path> <branch>"))?;
            cmd.args(["add", "-b", branch, path]);
        }
        "remove" => {
            let path = args.get(1).ok_or_else(|| anyhow!("Usage: devtop worktree remove <path>"))?;
            cmd.args(["remove", path]);
        }
        _ => return Err(anyhow!("Usage: devtop worktree <list|add|remove> [args]")),
    }
    let output = cmd.output().await.context("Git is required for worktree management")?;
    if !output.status.success() { return Err(anyhow!("{}", String::from_utf8_lossy(&output.stderr).trim())); }
    print!("{}", String::from_utf8_lossy(&output.stdout));
    Ok(())
}

async fn run_task(kind: &str, args: &[String]) -> Result<()> {
    let root = std::env::current_dir()?;
    let (program, command_args) = if !args.is_empty() {
        (args[0].clone(), args[1..].to_vec())
    } else if root.join("package.json").exists() {
        let body = fs::read_to_string(root.join("package.json"))?;
        let json: serde_json::Value = serde_json::from_str(&body).unwrap_or_default();
        if json.pointer(&format!("/scripts/{kind}")).is_some() {
            let manager = if root.join("pnpm-lock.yaml").exists() { "pnpm" } else if root.join("yarn.lock").exists() { "yarn" } else { "npm" };
            let mut a = if manager == "npm" { vec!["run".to_string(), kind.to_string()] } else { vec![kind.to_string()] };
            if manager != "npm" { a.insert(0, "run".to_string()); }
            (manager.to_string(), a)
        } else if kind == "build" && root.join("Cargo.toml").exists() { ("cargo".into(), vec!["build".into()]) }
        else if kind == "test" && root.join("Cargo.toml").exists() { ("cargo".into(), vec!["test".into()]) }
        else { return Err(anyhow!("No {kind} script detected. Supply an explicit command: devtop {kind} <program> [args...]")); }
    } else if root.join("Cargo.toml").exists() {
        ("cargo".into(), vec![if kind == "build" { "build" } else { "test" }.into()])
    } else {
        return Err(anyhow!("No supported project manifest found. Supply an explicit command."));
    };
    println!("Running: {program} {}", command_args.join(" "));
    let status = Command::new(&program).args(&command_args).current_dir(&root).status().await
        .with_context(|| format!("Could not start {program}"))?;
    if !status.success() { return Err(anyhow!("{kind} command failed with {status}")); }
    Ok(())
}

async fn dependencies(args: &[String]) -> Result<()> {
    let root = root_arg(args);
    let (program, a) = if root.join("package.json").exists() {
        let manager = if root.join("pnpm-lock.yaml").exists() { "pnpm" } else if root.join("yarn.lock").exists() { "yarn" } else { "npm" };
        if manager == "npm" { (manager, vec!["ls", "--depth=0"]) } else { (manager, vec!["list", "--depth=0"]) }
    } else if root.join("Cargo.toml").exists() { ("cargo", vec!["tree", "--depth", "1"]) }
    else { return Err(anyhow!("No supported package manifest found in {}", root.display())); };
    let output = Command::new(program).args(a).current_dir(&root).output().await
        .with_context(|| format!("{program} is not installed or not on PATH"))?;
    print!("{}", String::from_utf8_lossy(&output.stdout));
    if !output.status.success() { eprintln!("{}", String::from_utf8_lossy(&output.stderr)); }
    Ok(())
}

async fn dns(host: &str) -> Result<()> {
    let started = std::time::Instant::now();
    let addresses = tokio::net::lookup_host((host, 443)).await
        .with_context(|| format!("DNS lookup failed for {host}"))?.collect::<Vec<_>>();
    println!("DNS results for {host} ({:.1} ms):", started.elapsed().as_secs_f64() * 1000.0);
    if addresses.is_empty() { println!("No records returned."); }
    for address in addresses { println!("  {address}"); }
    Ok(())
}

async fn certificate(host: &str) -> Result<()> {
    if host.is_empty() || host.starts_with('-') || !host.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '.' || ch == ':' || ch == '[' || ch == ']') {
        return Err(anyhow!("Invalid hostname. Use only letters, numbers, dots, hyphens, or IPv6 brackets."));
    }
    #[cfg(windows)]
    let mut shell = Command::new("cmd");
    #[cfg(windows)]
    shell.args(["/C"]);
    #[cfg(not(windows))]
    let mut shell = Command::new("sh");
    #[cfg(not(windows))]
    shell.arg("-lc");
    #[cfg(windows)]
    let command = format!("openssl s_client -connect {0}:443 -servername {0} < NUL 2> NUL | openssl x509 -noout -subject -issuer -dates", host);
    #[cfg(not(windows))]
    let command = format!("openssl s_client -connect {0}:443 -servername {0} </dev/null 2>/dev/null | openssl x509 -noout -subject -issuer -dates", host);
    let status = shell.arg(command).status().await.context("Could not start shell")?;
    if !status.success() { return Err(anyhow!("Certificate inspection failed. Ensure OpenSSL is installed and the hostname is reachable.")); }
    Ok(())
}

async fn cache(args: &[String]) -> Result<()> {
    let home = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")).map(PathBuf::from)
        .ok_or_else(|| anyhow!("Could not determine the home directory"))?;
    let locations = [
        ("npm", home.join(".npm")),
        ("pnpm", home.join("AppData/Local/pnpm/store")),
        ("yarn", home.join(".cache/yarn")),
        ("Cargo", home.join(".cargo/registry")),
    ];
    println!("Package cache locations (inspection only):");
    for (name, path) in locations {
        if path.exists() { println!("  [found] {name}: {}", path.display()); }
        else { println!("  [missing] {name}: {}", path.display()); }
    }
    if args.iter().any(|a| a == "--clean") {
        println!("Automatic cache deletion is intentionally disabled here. Use the package manager's own cache-clean command after reviewing its target.");
    }
    Ok(())
}


async fn health(args: &[String]) -> Result<()> {
    if args.is_empty() { return Err(anyhow!("Usage: devtop health <http(s)://url> [url...]")); }
    let client = reqwest::Client::builder().timeout(Duration::from_secs(10)).build()?;
    let mut failures = 0usize;
    for url in args {
        let started = std::time::Instant::now();
        match client.get(url).send().await {
            Ok(response) => {
                let status = response.status();
                let elapsed = started.elapsed().as_millis();
                if status.is_success() {
                    println!("[healthy] {url} — HTTP {status} — {elapsed} ms");
                } else {
                    failures += 1;
                    println!("[warning] {url} — HTTP {status} — {elapsed} ms");
                }
            }
            Err(error) => {
                failures += 1;
                println!("[unreachable] {url} — {error}");
            }
        }
    }
    println!("Checked {} endpoint(s); {} issue(s).", args.len(), failures);
    Ok(())
}

async fn api_inspect(args: &[String]) -> Result<()> {
    let method = args.first().ok_or_else(|| anyhow!("Usage: devtop api <GET|POST|PUT|PATCH|DELETE> <url> [body]"))?;
    let url = args.get(1).ok_or_else(|| anyhow!("Usage: devtop api <GET|POST|PUT|PATCH|DELETE> <url> [body]"))?;
    let method = reqwest::Method::from_bytes(method.to_ascii_uppercase().as_bytes())
        .map_err(|_| anyhow!("Invalid HTTP method"))?;
    let client = reqwest::Client::builder().timeout(Duration::from_secs(30)).build()?;
    let mut request = client.request(method.clone(), url);
    if args.len() > 2 {
        request = request.header(reqwest::header::CONTENT_TYPE, "application/json").body(args[2..].join(" "));
    }
    let started = std::time::Instant::now();
    let response = request.send().await.with_context(|| format!("Request failed: {method} {url}"))?;
    let elapsed = started.elapsed().as_millis();
    println!("{method} {url}");
    println!("HTTP {} | {} ms", response.status(), elapsed);
    for (name, value) in response.headers() {
        println!("{}: {}", name, value.to_str().unwrap_or("<binary>"));
    }
    let body = response.text().await.unwrap_or_else(|e| format!("<body read failed: {e}>"));
    let mut shown = body.chars().take(12_000).collect::<String>();
    if body.chars().count() > 12_000 { shown.push_str("\n...[response truncated at 12,000 characters]"); }
    println!("\n{shown}");
    Ok(())
}

fn error_scan(root: &Path) -> Result<()> {
    fn visit(dir: &Path, depth: usize, matches: &mut Vec<(PathBuf, usize, String)>) {
        if depth > 4 || matches.len() >= 100 { return; }
        let Ok(entries) = fs::read_dir(dir) else { return };
        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(kind) = entry.file_type() else { continue };
            if kind.is_symlink() { continue; }
            if kind.is_dir() {
                if ![".git", "node_modules", "target", "dist", "build", ".next"].contains(&entry.file_name().to_string_lossy().as_ref()) {
                    visit(&path, depth + 1, matches);
                }
            } else if path.extension().and_then(|v| v.to_str()) == Some("log") {
                if let Ok(body) = fs::read_to_string(&path) {
                    for (index, line) in body.lines().enumerate() {
                        let lower = line.to_ascii_lowercase();
                        if ["error", "fatal", "panic", "exception"].iter().any(|needle| lower.contains(needle)) {
                            let marker = ["fatal", "panic", "exception", "error"].iter().find(|needle| lower.contains(**needle)).copied().unwrap_or("error");
                            matches.push((path.clone(), index + 1, marker.to_string()));
                            if matches.len() >= 100 { break; }
                        }
                    }
                }
            }
        }
    }
    if !root.is_dir() { return Err(anyhow!("Directory does not exist: {}", root.display())); }
    let mut matches = Vec::new();
    visit(root, 0, &mut matches);
    if matches.is_empty() { println!("No error markers found in .log files."); }
    else {
        println!("Potential log issues (message contents are intentionally not printed):");
        for (path, line, marker) in &matches { println!("{}:{} [{}]", path.display(), line, marker); }
    }
    println!("{} matching line(s).", matches.len());
    Ok(())
}


fn resources() -> Result<()> {
    use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System};
    let mut sys = System::new();
    sys.refresh_memory();
    sys.refresh_cpu_usage();
    sys.refresh_processes_specifics(ProcessesToUpdate::All, true, ProcessRefreshKind::everything());
    println!("System resources");
    println!("CPU: {:.1}%", sys.global_cpu_usage());
    println!("Memory: {:.1} / {:.1} GB ({:.1}%)",
        sys.used_memory() as f64 / 1_073_741_824.0,
        sys.total_memory() as f64 / 1_073_741_824.0,
        if sys.total_memory() == 0 { 0.0 } else { sys.used_memory() as f64 * 100.0 / sys.total_memory() as f64 });
    let mut processes = sys.processes().iter().map(|(pid, p)| (
        p.cpu_usage(), p.memory(), pid.as_u32(), p.name().to_string_lossy().to_string()
    )).collect::<Vec<_>>();
    processes.sort_by(|a,b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    println!("\nTop processes:");
    println!("{:<8} {:>7} {:>10}  NAME", "PID", "CPU", "MEMORY");
    for (cpu, mem, pid, name) in processes.into_iter().take(15) {
        println!("{:<8} {:>6.1}% {:>8.1} MB  {}", pid, cpu, mem as f64 / 1_048_576.0, name);
    }
    Ok(())
}

async fn monitor(args: &[String]) -> Result<()> {
    if args.is_empty() { return Err(anyhow!("Usage: devtop monitor <http(s)://url> [url...]")); }
    let client = reqwest::Client::builder().timeout(Duration::from_secs(8)).build()?;
    println!("Monitoring {} endpoint(s). Press Ctrl+C to stop.", args.len());
    loop {
        for url in args {
            let started = std::time::Instant::now();
            match client.get(url).send().await {
                Ok(response) => println!("[{}] {} HTTP {} — {} ms",
                    chrono::Local::now().format("%H:%M:%S"), url, response.status(), started.elapsed().as_millis()),
                Err(error) => println!("[{}] {} UNREACHABLE — {}",
                    chrono::Local::now().format("%H:%M:%S"), url, error),
            }
        }
        tokio::select! {
            _ = tokio::time::sleep(Duration::from_secs(5)) => {},
            _ = tokio::signal::ctrl_c() => { println!("\nMonitoring stopped."); break; }
        }
    }
    Ok(())
}

async fn database_check(args: &[String]) -> Result<()> {
    use tokio::net::TcpStream;
    if args.is_empty() { return Err(anyhow!("Usage: devtop db <host:port> [host:port...]")); }
    for target in args {
        let (host, port) = target.rsplit_once(':').ok_or_else(|| anyhow!("Expected host:port, got {target}"))?;
        let port: u16 = port.parse().map_err(|_| anyhow!("Invalid port in {target}"))?;
        let started = std::time::Instant::now();
        match tokio::time::timeout(Duration::from_secs(3), TcpStream::connect((host.trim_matches(['[',']']), port))).await {
            Ok(Ok(_)) => println!("[reachable] {target} — TCP connected in {} ms", started.elapsed().as_millis()),
            Ok(Err(e)) => println!("[unreachable] {target} — {e}"),
            Err(_) => println!("[timeout] {target} — exceeded 3 seconds"),
        }
    }
    println!("TCP reachability only; this does not authenticate or execute database queries.");
    Ok(())
}

async fn plugin(args: &[String]) -> Result<()> {
    let action = args.first().map(String::as_str).unwrap_or("list");
    let root = std::env::current_dir()?.join(".devtop").join("plugins");
    if action == "run" {
        let name = args.get(1).ok_or_else(|| anyhow!("Usage: devtop plugin run <name> [args...]"))?;
        if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
            return Err(anyhow!("Invalid plugin name."));
        }
        let dir = root.join(name);
        let manifest = dir.join("plugin.toml");
        let body = fs::read_to_string(&manifest).with_context(|| format!("Plugin manifest not found: {}", manifest.display()))?;
        let parsed: toml::Value = toml::from_str(&body)?;
        let command = parsed.get("plugin").and_then(|v| v.get("command")).and_then(|v| v.as_str())
            .ok_or_else(|| anyhow!("Plugin manifest must define plugin.command"))?;
        let configured = parsed.get("plugin").and_then(|v| v.get("args")).and_then(|v| v.as_array())
            .map(|items| items.iter().filter_map(|v| v.as_str().map(str::to_string)).collect::<Vec<_>>()).unwrap_or_default();
        println!("Running local plugin '{name}'. Review its manifest before execution.");
        #[cfg(windows)]
        let mut process = {
            let extension = PathBuf::from(command).extension().and_then(|v| v.to_str()).unwrap_or("").to_ascii_lowercase();
            if extension == "cmd" || extension == "bat" {
                let mut cmd = Command::new("cmd");
                cmd.arg("/C").arg(command);
                cmd
            } else { Command::new(command) }
        };
        #[cfg(not(windows))]
        let mut process = Command::new(command);
        let status = process.args(configured).args(&args[2..]).current_dir(&dir).status().await
            .with_context(|| format!("Could not launch plugin command '{command}'"))?;
        if !status.success() { return Err(anyhow!("Plugin '{name}' exited with {status}")); }
        return Ok(());
    }
    if action != "list" { return Err(anyhow!("Usage: devtop plugin <list|run> [name] [args...]")); }
    if !root.is_dir() { println!("No local plugins installed. Expected manifests under {}", root.display()); return Ok(()); }
    let mut found = 0usize;
    for entry in fs::read_dir(&root)?.flatten() {
        let path = entry.path().join("plugin.toml");
        if !path.is_file() { continue; }
        let body = fs::read_to_string(&path)?;
        let parsed: toml::Value = toml::from_str(&body).with_context(|| format!("Invalid plugin manifest: {}", path.display()))?;
        let name = parsed.get("plugin").and_then(|v| v.get("name")).and_then(|v| v.as_str()).unwrap_or("unnamed");
        let version = parsed.get("plugin").and_then(|v| v.get("version")).and_then(|v| v.as_str()).unwrap_or("unknown");
        let description = parsed.get("plugin").and_then(|v| v.get("description")).and_then(|v| v.as_str()).unwrap_or("");
        println!("{name} v{version} — {description}");
        found += 1;
    }
    if found == 0 { println!("No plugin.toml manifests found."); }
    Ok(())
}


async fn task(args: &[String]) -> Result<()> {
    let action = args.first().map(String::as_str).unwrap_or("list");
    let root = std::env::current_dir()?;
    let config_path = root.join(".devtop.toml");
    let body = fs::read_to_string(&config_path).with_context(|| format!("Missing {}", config_path.display()))?;
    let config: toml::Value = toml::from_str(&body).context("Invalid .devtop.toml")?;
    let tasks = config.get("tasks").and_then(|v| v.as_table())
        .ok_or_else(|| anyhow!("Add [tasks.<name>] sections to .devtop.toml"))?;
    if action == "list" {
        if tasks.is_empty() { println!("No tasks configured."); }
        for (name, value) in tasks {
            let description = value.get("description").and_then(|v| v.as_str()).unwrap_or("");
            let command = value.get("command").and_then(|v| v.as_str()).unwrap_or("<missing command>");
            println!("{name:<20} {command}  {description}");
        }
        return Ok(());
    }
    if action != "run" { return Err(anyhow!("Usage: devtop task <list|run> [name]")); }
    let name = args.get(1).ok_or_else(|| anyhow!("Usage: devtop task run <name>"))?;
    let mut completed = std::collections::HashSet::new();
    let mut active = std::collections::HashSet::new();
    run_task_workflow(name, tasks, &root, &mut completed, &mut active).await
}

fn run_task_workflow<'a>(
    name: &'a str,
    tasks: &'a toml::map::Map<String, toml::Value>,
    root: &'a Path,
    completed: &'a mut std::collections::HashSet<String>,
    active: &'a mut std::collections::HashSet<String>,
) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<()>> + 'a>> {
    Box::pin(async move {
        if completed.contains(name) { return Ok(()); }
        if !active.insert(name.to_string()) { return Err(anyhow!("Task dependency cycle detected at '{name}'")); }
        let value = tasks.get(name).ok_or_else(|| anyhow!("Task '{name}' is not configured"))?;
        if let Some(deps) = value.get("depends_on").and_then(|v| v.as_array()) {
            for dep in deps {
                let dep = dep.as_str().ok_or_else(|| anyhow!("Task '{name}' has a non-string dependency"))?;
                run_task_workflow(dep, tasks, root, completed, active).await?;
            }
        }
        let command = value.get("command").and_then(|v| v.as_str())
            .ok_or_else(|| anyhow!("Task '{name}' has no command"))?;
        let dir = value.get("dir").and_then(|v| v.as_str()).map(|v| root.join(v)).unwrap_or_else(|| root.to_path_buf());
        if !dir.is_dir() { return Err(anyhow!("Task '{name}' directory does not exist: {}", dir.display())); }
        println!("\n==> {name}: {command}");
        #[cfg(windows)]
        let status = {
            let mut cmd = Command::new("cmd");
            cmd.args(["/C", command]).current_dir(&dir);
            if let Some(env) = value.get("env").and_then(|v| v.as_table()) {
                for (key, val) in env {
                    if let Some(val) = val.as_str() { cmd.env(key, val); }
                }
            }
            cmd.status().await?
        };
        #[cfg(not(windows))]
        let status = {
            let mut cmd = Command::new("sh");
            cmd.arg("-lc").arg(command).current_dir(&dir);
            if let Some(env) = value.get("env").and_then(|v| v.as_table()) {
                for (key, val) in env {
                    if let Some(val) = val.as_str() { cmd.env(key, val); }
                }
            }
            cmd.status().await?
        };
        if !status.success() { return Err(anyhow!("Task '{name}' failed with {status}; remaining tasks were not run")); }
        active.remove(name);
        completed.insert(name.to_string());
        Ok(())
    })
}
