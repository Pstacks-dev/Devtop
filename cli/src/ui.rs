use crate::app::{ActiveTab, App};
use crate::logs::LogTarget;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Cell, Paragraph, Row, Table, Tabs, Wrap};
use ratatui::Frame;

pub fn render(f: &mut Frame, app: &mut App) {
    let area = f.area();

    let mut constraints = vec![
        Constraint::Length(3), // Header & Tabs
    ];
    if app.search_mode || !app.search_query.is_empty() {
        constraints.push(Constraint::Length(3)); // Search bar
    }
    if app.log_tailer.open {
        constraints.push(Constraint::Percentage(55)); // Main table
        constraints.push(Constraint::Percentage(45)); // Split-pane log drawer
    } else {
        constraints.push(Constraint::Min(5)); // Main table
    }
    constraints.push(Constraint::Length(2)); // Status + Keybindings bar

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints(constraints)
        .split(area);

    let mut idx = 0;
    render_header(f, app, chunks[idx]);
    idx += 1;

    if app.search_mode || !app.search_query.is_empty() {
        render_search_bar(f, app, chunks[idx]);
        idx += 1;
    }

    render_main(f, app, chunks[idx]);
    idx += 1;

    if app.log_tailer.open {
        render_log_drawer(f, app, chunks[idx]);
        idx += 1;
    }

    render_footer(f, app, chunks[idx]);
}

fn render_header(f: &mut Frame, app: &App, area: Rect) {
    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Min(40), Constraint::Length(34)])
        .split(area);

    let titles = [
        "1 Ports",
        "2 Docker",
        "3 Proxy",
        "4 Workspace",
        "5 Network",
    ]
    .iter()
    .map(|t| Line::from(Span::raw(*t)))
    .collect::<Vec<_>>();

    let tabs = Tabs::new(titles)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Rgb(183, 195, 181)))
                .title(Span::styled(
                    " DEVTOP ",
                    Style::default()
                        .fg(Color::Rgb(35, 32, 28))
                        .bg(Color::Rgb(54, 96, 70))
                        .add_modifier(Modifier::BOLD),
                )),
        )
        .select(app.tab.index())
        .style(Style::default().fg(Color::Rgb(83, 91, 81)))
        .highlight_style(
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        );

    f.render_widget(tabs, cols[0]);

    let mem_used_gb = app.system.mem_used_bytes as f64 / (1024.0 * 1024.0 * 1024.0);
    let mem_total_gb = app.system.mem_total_bytes as f64 / (1024.0 * 1024.0 * 1024.0);
    let stats_text = format!(
        "CPU {:>4.1}% | RAM {:>4.1}/{:.1}G",
        app.system.cpu_percent, mem_used_gb, mem_total_gb
    );

    let stats = Paragraph::new(Line::from(Span::styled(
        stats_text,
        Style::default().fg(Color::Rgb(54, 96, 70)),
    )))
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::DarkGray))
            .title(" Host "),
    );
    f.render_widget(stats, cols[1]);
}

fn render_search_bar(f: &mut Frame, app: &App, area: Rect) {
    let cursor = if app.search_mode { "_" } else { "" };
    let text = format!("/{}{}", app.search_query, cursor);
    let border_color = if app.search_mode {
        Color::Rgb(194, 112, 67)
    } else {
        Color::DarkGray
    };
    let bar = Paragraph::new(text)
        .style(Style::default().fg(Color::Yellow))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(border_color))
                .title(" Filter (Esc to clear) "),
        );
    f.render_widget(bar, area);
}

fn render_main(f: &mut Frame, app: &mut App, area: Rect) {
    match app.tab {
        ActiveTab::Ports => render_ports_table(f, app, area),
        ActiveTab::Docker => render_docker_table(f, app, area),
        ActiveTab::Proxy => render_coming_soon(
            f,
            area,
            "HTTP Reverse Proxy & Sniffer (Milestone 2)",
            "On-demand localhost proxies, live method/status/latency/body inspection, and one-key replay ('p').",
        ),
        ActiveTab::Workspace => render_coming_soon(
            f,
            area,
            "Workspace Auditor, Git Radar & Cache Cleaner (Milestone 2)",
            ".env conflict detection, git2 dirty-repo radar, and node_modules/target/ build bloat cleaner ('d').",
        ),
        ActiveTab::Network => render_coming_soon(
            f,
            area,
            "Network Diagnostics & .devtop.toml Stack Launcher (Milestone 2)",
            "Async DNS/gateway/upstream latency checks and one-key .devtop.toml multi-service stack launcher.",
        ),
    }
}

fn render_ports_table(f: &mut Frame, app: &mut App, area: Rect) {
    let header = Row::new(vec![
        Cell::from("PORT"),
        Cell::from("PROTO"),
        Cell::from("PROJECT / PROCESS"),
        Cell::from("STACK"),
        Cell::from("PID"),
        Cell::from("CPU%"),
        Cell::from("RAM"),
        Cell::from("MGD"),
        Cell::from("CWD"),
    ])
    .style(
        Style::default()
            .fg(Color::Cyan)
            .add_modifier(Modifier::BOLD),
    )
    .height(1);

    let filtered = app.filtered_ports();
    let rows = filtered.iter().map(|p| {
        let ram_mb = p.memory_bytes as f64 / (1024.0 * 1024.0);
        let stack_color = match p.project_type.as_str() {
            "node" => Color::Green,
            "rust" => Color::Rgb(194, 112, 67),
            "go" => Color::Cyan,
            "python" => Color::Yellow,
            _ => Color::DarkGray,
        };
        let cwd_str = p.cwd.as_deref().unwrap_or("-");
        let mgd = if p.managed { "●" } else { "-" };

        Row::new(vec![
            Cell::from(format!(":{}", p.port)).style(Style::default().fg(Color::Rgb(54, 96, 70))),
            Cell::from(p.protocol.clone()).style(Style::default().fg(Color::DarkGray)),
            Cell::from(p.display_label.clone()).style(
                Style::default()
                    .fg(Color::White)
                    .add_modifier(Modifier::BOLD),
            ),
            Cell::from(p.project_type.clone()).style(Style::default().fg(stack_color)),
            Cell::from(p.pid.to_string()),
            Cell::from(format!("{:.1}%", p.cpu_percent)),
            Cell::from(format!("{:.0}M", ram_mb)),
            Cell::from(mgd).style(Style::default().fg(if p.managed {
                Color::Green
            } else {
                Color::DarkGray
            })),
            Cell::from(cwd_str.to_string()).style(Style::default().fg(Color::Gray)),
        ])
    });

    let widths = [
        Constraint::Length(7),
        Constraint::Length(6),
        Constraint::Percentage(28),
        Constraint::Length(7),
        Constraint::Length(8),
        Constraint::Length(7),
        Constraint::Length(7),
        Constraint::Length(4),
        Constraint::Percentage(30),
    ];

    let title = format!(" Listening Ports & Projects ({}) ", filtered.len());
    let table = Table::new(rows, widths)
        .header(header)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::DarkGray))
                .title(title),
        )
        .row_highlight_style(
            Style::default()
                .bg(Color::Rgb(225, 233, 224))
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("▶ ");

    f.render_stateful_widget(table, area, &mut app.ports_state);
}

fn render_docker_table(f: &mut Frame, app: &mut App, area: Rect) {
    if !app.docker_available {
        let msg = app
            .docker_error
            .as_deref()
            .unwrap_or("Docker daemon is not reachable.");
        let p = Paragraph::new(format!(
            "Docker Offline\n\n{}\n\nStart Docker Desktop / dockerd and press 'R' to refresh.",
            msg
        ))
        .style(Style::default().fg(Color::Yellow))
        .wrap(Wrap { trim: true })
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::DarkGray))
                .title(" Docker Containers "),
        );
        f.render_widget(p, area);
        return;
    }

    let header = Row::new(vec![
        Cell::from("CONTAINER"),
        Cell::from("IMAGE"),
        Cell::from("STATE"),
        Cell::from("STATUS"),
        Cell::from("PORTS"),
        Cell::from("COMPOSE"),
    ])
    .style(
        Style::default()
            .fg(Color::Cyan)
            .add_modifier(Modifier::BOLD),
    );

    let filtered = app.filtered_containers();
    let rows = filtered.iter().map(|c| {
        let state_color = match c.state.as_str() {
            "running" => Color::Green,
            "exited" => Color::Rgb(174, 72, 53),
            "paused" => Color::Yellow,
            _ => Color::Gray,
        };
        Row::new(vec![
            Cell::from(c.name.clone()).style(
                Style::default()
                    .fg(Color::White)
                    .add_modifier(Modifier::BOLD),
            ),
            Cell::from(c.image.clone()).style(Style::default().fg(Color::Gray)),
            Cell::from(c.state.clone()).style(Style::default().fg(state_color)),
            Cell::from(c.status.clone()),
            Cell::from(if c.ports_summary.is_empty() {
                "-".to_string()
            } else {
                c.ports_summary.clone()
            })
            .style(Style::default().fg(Color::LightCyan)),
            Cell::from(c.compose_project.clone().unwrap_or_else(|| "-".to_string()))
                .style(Style::default().fg(Color::DarkGray)),
        ])
    });

    let widths = [
        Constraint::Percentage(22),
        Constraint::Percentage(25),
        Constraint::Length(10),
        Constraint::Percentage(20),
        Constraint::Percentage(15),
        Constraint::Length(14),
    ];

    let title = format!(" Docker Containers ({}) ", filtered.len());
    let table = Table::new(rows, widths)
        .header(header)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::DarkGray))
                .title(title),
        )
        .row_highlight_style(
            Style::default()
                .bg(Color::Rgb(30, 41, 59))
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("▶ ");

    f.render_stateful_widget(table, area, &mut app.containers_state);
}

fn render_coming_soon(f: &mut Frame, area: Rect, title: &str, desc: &str) {
    let p = Paragraph::new(format!("\n  {}\n\n  {}", title, desc))
        .style(Style::default().fg(Color::Gray))
        .wrap(Wrap { trim: true })
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::DarkGray))
                .title(format!(" {} ", title)),
        );
    f.render_widget(p, area);
}

fn render_log_drawer(f: &mut Frame, app: &App, area: Rect) {
    let target_label = match &app.log_tailer.target {
        Some(LogTarget::Process { pid, label }) => format!("Process: {} (PID {})", label, pid),
        Some(LogTarget::Container { label, .. }) => format!("Container: {}", label),
        None => "No target selected".to_string(),
    };

    let visible_height = area.height.saturating_sub(2) as usize;
    let total = app.log_tailer.lines.len();
    let start = if app.log_tailer.auto_scroll {
        total.saturating_sub(visible_height)
    } else {
        app.log_tailer
            .scroll_offset
            .min(total.saturating_sub(visible_height))
    };

    let log_lines: Vec<Line> = app
        .log_tailer
        .lines
        .iter()
        .skip(start)
        .take(visible_height)
        .map(|entry| {
            let upper = entry.text.to_uppercase();
            let text_style = if upper.contains("PANIC")
                || upper.contains("FATAL")
                || upper.contains("ERROR")
                || upper.contains("ERR!")
            {
                Style::default().fg(Color::Red).add_modifier(Modifier::BOLD)
            } else if upper.contains("WARN") {
                Style::default().fg(Color::Yellow)
            } else if entry.text.trim_start().starts_with("at ")
                || entry.text.contains("stack backtrace")
            {
                Style::default().fg(Color::LightRed)
            } else if entry.stream == "system" {
                Style::default().fg(Color::Cyan)
            } else if entry.stream == "stderr" {
                Style::default().fg(Color::Rgb(194, 112, 67))
            } else {
                Style::default().fg(Color::Gray)
            };

            Line::from(vec![
                Span::styled(
                    format!("{} ", entry.timestamp),
                    Style::default().fg(Color::DarkGray),
                ),
                Span::styled(entry.text.clone(), text_style),
            ])
        })
        .collect();

    let title = format!(" Live Logs — {} (l to close) ", target_label);
    let para = Paragraph::new(log_lines)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Cyan))
                .title(title),
        )
        .wrap(Wrap { trim: false });

    f.render_widget(para, area);
}

fn render_footer(f: &mut Frame, app: &App, area: Rect) {
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(1), Constraint::Length(1)])
        .split(area);

    let status_style = if app.status_is_err {
        Style::default().fg(Color::Red).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::Rgb(54, 96, 70))
    };
    f.render_widget(Paragraph::new(app.status_msg.clone()).style(status_style), rows[0]);

    let hints = match app.tab {
        ActiveTab::Ports => {
            " [↑/↓] Move  [/] Search  [r] Restart  [x] Kill  [l/Enter] Logs  [R] Refresh  [Tab] Switch  [q] Quit"
        }
        ActiveTab::Docker => {
            " [j/k] Move  [/] Filter  [s] Start/Stop  [r] Restart  [l/Enter] Logs  [R] Refresh  [Tab] Switch  [q] Quit"
        }
        _ => " [1-5/Tab] Switch Tab  [l] Toggle Logs  [R] Refresh  [q] Quit",
    };
    f.render_widget(
        Paragraph::new(hints).style(Style::default().fg(Color::DarkGray)),
        rows[1],
    );
}
