mod app;
mod docker;
mod logs;
mod ports;
mod process;
mod ui;

use anyhow::Result;
use app::{ActiveTab, App, BgEvent};
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;
use std::io;
use std::time::Duration;
use tokio::sync::mpsc;

#[tokio::main]
async fn main() -> Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let res = run_app(&mut terminal).await;

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    if let Err(err) = res {
        eprintln!("DevTop error: {err:?}");
    }
    Ok(())
}

async fn run_app(terminal: &mut Terminal<CrosstermBackend<io::Stdout>>) -> Result<()> {
    let (bg_tx, mut bg_rx) = mpsc::unbounded_channel::<BgEvent>();
    let mut app = App::new(bg_tx);

    // Initial scan
    app.trigger_refresh();

    let mut refresh_interval = tokio::time::interval(Duration::from_millis(2500));

    loop {
        app.log_tailer.drain();

        while let Ok(ev) = bg_rx.try_recv() {
            app.handle_bg_event(ev);
        }

        terminal.draw(|f| ui::render(f, &mut app))?;

        if app.should_quit {
            app.log_tailer.stop();
            break;
        }

        // Poll keyboard events briefly so UI stays 60fps responsive for logs
        if event::poll(Duration::from_millis(50))? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    handle_key(&mut app, key.code, key.modifiers).await;
                }
            }
        }

        tokio::select! {
            _ = refresh_interval.tick() => {
                app.trigger_refresh();
            }
            else => {}
        }
    }

    Ok(())
}

async fn handle_key(app: &mut App, code: KeyCode, modifiers: KeyModifiers) {
    if modifiers.contains(KeyModifiers::CONTROL) && code == KeyCode::Char('c') {
        app.should_quit = true;
        return;
    }

    if app.search_mode {
        match code {
            KeyCode::Esc => {
                app.search_mode = false;
                app.search_query.clear();
            }
            KeyCode::Enter => {
                app.search_mode = false;
            }
            KeyCode::Backspace => {
                app.search_query.pop();
            }
            KeyCode::Char(c) => {
                app.search_query.push(c);
            }
            _ => {}
        }
        return;
    }

    match code {
        KeyCode::Char('q') => app.should_quit = true,
        KeyCode::Esc => {
            if !app.search_query.is_empty() {
                app.search_query.clear();
            } else if app.log_tailer.open {
                app.log_tailer.open = false;
                app.log_tailer.stop();
            }
        }
        KeyCode::Tab => app.tab = app.tab.next(),
        KeyCode::Char('1') => app.tab = ActiveTab::Ports,
        KeyCode::Char('2') => app.tab = ActiveTab::Docker,
        KeyCode::Char('3') => app.tab = ActiveTab::Proxy,
        KeyCode::Char('4') => app.tab = ActiveTab::Workspace,
        KeyCode::Char('5') => app.tab = ActiveTab::Network,

        KeyCode::Char('j') | KeyCode::Down => app.move_down(),
        KeyCode::Char('k') | KeyCode::Up => app.move_up(),

        KeyCode::Char('/') => {
            app.search_mode = true;
        }
        KeyCode::Char('R') => {
            app.set_status("Refreshing...".to_string(), false);
            app.trigger_refresh();
        }
        KeyCode::Char('l') => {
            app.toggle_or_tail_logs(false).await;
        }
        KeyCode::Enter => {
            app.toggle_or_tail_logs(true).await;
        }
        KeyCode::Char('r') => {
            app.restart_selected();
        }
        KeyCode::Char('x') => {
            app.kill_selected(false);
        }
        KeyCode::Char('X') => {
            app.kill_selected(true);
        }
        KeyCode::Char('s') => {
            app.toggle_container_selected();
        }
        _ => {}
    }
}
