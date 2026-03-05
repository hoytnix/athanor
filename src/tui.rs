use crate::app::App;
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::{Backend, CrosstermBackend},
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Paragraph},
    Frame, Terminal,
};
use std::error::Error;
use std::io;
use std::time::{Duration, Instant};
use tokio::sync::mpsc;
use crate::app::AppEvent;

pub fn run_app(mut app: App) -> Result<(), Box<dyn Error>> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let (tx, mut rx) = mpsc::unbounded_channel::<AppEvent>();

    let tick_rate = Duration::from_millis(100);
    let mut last_tick = Instant::now();

    loop {
        terminal.draw(|f| ui(f, &app))?;

        let timeout = tick_rate
            .checked_sub(last_tick.elapsed())
            .unwrap_or_else(|| Duration::from_secs(0));

        if crossterm::event::poll(timeout)? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    match key.code {
                        KeyCode::Esc => app.should_quit = true,
                        KeyCode::Enter => {
                            if let Some(intent) = app.submit_intent() {
                                if intent.to_lowercase() == "exit" || intent.to_lowercase() == "quit" {
                                    app.should_quit = true;
                                } else {
                                    let req_prompt = intent.clone();
                                    let req_dir = app.directory.clone();
                                    let req_api = app.config.gemini_api_key.clone().unwrap_or_default();
                                    let req_model = app.config.default_model.clone();
                                    let req_tx = tx.clone();
                                    
                                    tokio::spawn(async move {
                                        let _ = crate::gemini::consult_oracle(
                                            req_prompt,
                                            req_dir,
                                            req_api,
                                            req_model,
                                            req_tx,
                                        ).await;
                                    });
                                }
                            }
                        }
                        KeyCode::Char(c) => {
                            app.input.content.push(c);
                        }
                        KeyCode::Backspace => {
                            app.input.content.pop();
                        }
                        _ => {}
                    }
                }
            }
        }

        while let Ok(event) = rx.try_recv() {
            match event {
                AppEvent::Log(msg) => app.log_msg(msg),
                AppEvent::Oracle(msg) => app.log_oracle(msg),
                AppEvent::OracleClear => app.oracle_logs.clear(),
            }
        }

        if last_tick.elapsed() >= tick_rate {
            app.on_tick();
            last_tick = Instant::now();
        }

        if app.should_quit {
            break;
        }
    }

    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    Ok(())
}

fn ui(f: &mut Frame, app: &App) {
    let size = f.size();

    let main_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1), // Header
            Constraint::Min(1),    // Main content
            Constraint::Length(3), // Input prompt
        ])
        .split(size);

    // Header
    let clock = chrono::Local::now().format("%H:%M:%S").to_string();
    let title = format!("ATHANOR CORE | FORGE ACTIVE | {}    {}", app.directory, clock);
    let header = Paragraph::new(title)
        .style(Style::default().fg(Color::Yellow));
    f.render_widget(header, main_layout[0]);

    // Split main content into logs (1/3) and oracle (2/3)
    let body_layout = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(33), Constraint::Percentage(67)])
        .split(main_layout[1]);

    // Logs widget (Cyan border)
    let logs_text: Vec<Line> = app
        .logs
        .iter()
        .map(|msg| Line::from(Span::raw(&msg.content)))
        .collect();
    let logs_widget = Paragraph::new(logs_text)
        .block(Block::default().borders(Borders::ALL).title("Logs").border_style(Style::default().fg(Color::Cyan)));
    f.render_widget(logs_widget, body_layout[0]);

    // Oracle widget (Orange border)
    let oracle_text: Vec<Line> = app
        .oracle_logs
        .iter()
        .map(|msg| Line::from(Span::raw(&msg.content)))
        .collect();
    let oracle_widget = Paragraph::new(if oracle_text.is_empty() {
        vec![Line::from(Span::styled("Awaiting intent...", Style::default().fg(Color::DarkGray)))]
    } else {
        oracle_text
    })
    .block(Block::default().borders(Borders::ALL).title("Oracle").border_style(Style::default().fg(Color::Rgb(255, 165, 0)))); // Rgb for Orange
    f.render_widget(oracle_widget, body_layout[1]);

    // Input Prompt (Green border)
    let input_lines = Line::from(vec![
        Span::raw("🔮 Enter Intent > "),
        Span::styled(&app.input.content, Style::default().fg(Color::White)),
    ]);
    let input_widget = Paragraph::new(input_lines)
        .block(Block::default().borders(Borders::ALL).title("Prompt").border_style(Style::default().fg(Color::Green)));
    f.render_widget(input_widget, main_layout[2]);
    
    // Set cursor explicitly
    f.set_cursor(
        main_layout[2].x + 19 + app.input.content.chars().count() as u16, // Width of "🔮 Enter Intent > " is ~18 chars + 1 for border
        main_layout[2].y + 1,
    );
}
