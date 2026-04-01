use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    widgets::{Block, Borders, Paragraph, Row, Table, Tabs, Sparkline, Gauge, BorderType},
    Frame, Terminal,
};
use std::{error::Error, io, time::{Duration, Instant}, collections::VecDeque};
use sysinfo::{System};

struct App {
    tabs: Vec<String>,
    tab_index: usize,
    input: String,
    cpu_history: VecDeque<u64>,
    network_up: VecDeque<u64>,
    ram_usage: u64,
    sys: System,
    last_tick: Instant,
    logs: Vec<(String, String, Color)>,
}

impl App {
    fn new() -> App {
        let mut sys = System::new_all();
        sys.refresh_all();
        App {
            tabs: vec![" BUSCADOR ".into(), " HARDWARE ".into(), " RED ".into(), " LOGS ".into()],
            tab_index: 0,
            input: String::new(),
            cpu_history: VecDeque::from(vec![0; 60]),
            network_up: VecDeque::from(vec![0; 60]),
            ram_usage: 0,
            sys,
            last_tick: Instant::now(),
            logs: vec![
                ("OK".into(), "Kernel Fedora 41 detectado".into(), Color::Green),
                ("INFO".into(), "Interfaz de red activa (wlp2s0)".into(), Color::Cyan),
            ],
        }
    }
    
    fn update(&mut self) {
        self.sys.refresh_cpu();
        self.sys.refresh_memory();
        
        // CPU Update
        let cpu = self.sys.global_cpu_info().cpu_usage() as u64;
        self.cpu_history.push_back(cpu);
        if self.cpu_history.len() > 60 { self.cpu_history.pop_front(); }
        
        // RAM Update
        self.ram_usage = self.sys.used_memory() / 1024 / 1024;

        // Simulación de Red (Para el Dashboard interactivo)
        let net = (cpu * 2 + 10) % 100;
        self.network_up.push_back(net);
        if self.network_up.len() > 60 { self.network_up.pop_front(); }
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let mut terminal = Terminal::new(CrosstermBackend::new(stdout))?;

    let mut app = App::new();
    let tick_rate = Duration::from_millis(150);

    loop {
        terminal.draw(|f| ui(f, &app))?;

        let timeout = tick_rate.checked_sub(app.last_tick.elapsed()).unwrap_or_default();
        if event::poll(timeout)? {
            if let Event::Key(key) = event::read()? {
                match key.code {
                    KeyCode::Char('q') => break,
                    KeyCode::Tab => app.tab_index = (app.tab_index + 1) % app.tabs.len(),
                    KeyCode::Char(c) => app.input.push(c),
                    KeyCode::Backspace => { app.input.pop(); },
                    KeyCode::Enter => {
                        app.logs.insert(0, ("QUERY".into(), format!("Buscando: {}", app.input), Color::Yellow));
                        app.input.clear();
                    },
                    _ => {}
                }
            }
        }

        if app.last_tick.elapsed() >= tick_rate {
            app.update();
            app.last_tick = Instant::now();
        }
    }

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen, DisableMouseCapture)?;
    Ok(())
}

fn ui(f: &mut Frame, app: &App) {
    let main_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(0), Constraint::Length(3)].as_ref())
        .split(f.size());

    // HEADER - TABS
    let titles: Vec<String> = app.tabs.iter().cloned().collect();
    f.render_widget(
        Tabs::new(titles)
            .block(Block::default().borders(Borders::ALL).border_type(BorderType::Rounded).title(" NEXORA PROFESIONAL "))
            .select(app.tab_index)
            .style(Style::default().fg(Color::Gray))
            .highlight_style(Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)),
        main_layout[0]
    );

    // BODY
    match app.tab_index {
        0 => render_search(f, app, main_layout[1]),
        1 => render_hardware(f, app, main_layout[1]),
        2 => render_network(f, app, main_layout[1]),
        _ => render_logs(f, app, main_layout[1]),
    }

    // FOOTER
    let footer = Paragraph::new(" [TAB] Cambiar Pestaña | [ENTER] Ejecutar Query | [Q] Salir de Nexora Dash ")
        .style(Style::default().fg(Color::DarkGray))
        .block(Block::default().borders(Borders::TOP));
    f.render_widget(footer, main_layout[2]);
}

fn render_search(f: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(30), Constraint::Percentage(70)].as_ref())
        .split(area);

    let input_block = Paragraph::new(format!("\n  ➜ {}", app.input))
        .style(Style::default().fg(Color::Green).add_modifier(Modifier::BOLD))
        .block(Block::default().borders(Borders::ALL).title(" TERMINAL DE ENTRADA ").border_type(BorderType::Double));
    f.render_widget(input_block, chunks[0]);

    let help = Paragraph::new("\n\nEscribe un comando o palabra clave para buscar en el índice invertido de Nexora.\n\nLos resultados se procesarán utilizando paralelismo nativo de Rust.")
        .alignment(ratatui::layout::Alignment::Center)
        .block(Block::default().borders(Borders::ALL).border_type(BorderType::Plain));
    f.render_widget(help, chunks[1]);
}

fn render_hardware(f: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Length(3), Constraint::Min(0)].as_ref())
        .split(area);

    let cpu_vec: Vec<u64> = app.cpu_history.iter().cloned().collect();
    let cpu_val = *cpu_vec.last().unwrap_or(&0);

    f.render_widget(Gauge::default().block(Block::default().borders(Borders::ALL).title(" CARGA ACTUAL CPU ")).gauge_style(Style::default().fg(Color::Green)).percent(cpu_val as u16), chunks[0]);
    f.render_widget(Sparkline::default().block(Block::default().borders(Borders::ALL).title(" HISTÓRICO DE PROCESAMIENTO ")).data(&cpu_vec).style(Style::default().fg(Color::Cyan)), chunks[1]);
    
    let stats = format!("MEMORIA RAM: {} MB / {}\nESTADO DEL KERNEL: ACTIVO\nUSUARIO: Robles42", app.ram_usage, "Fedora Linux");
    f.render_widget(Paragraph::new(stats).block(Block::default().borders(Borders::ALL).title(" DETALLES DEL SISTEMA ")), chunks[2]);
}

fn render_network(f: &mut Frame, app: &App, area: Rect) {
    let net_vec: Vec<u64> = app.network_up.iter().cloned().collect();
    f.render_widget(Sparkline::default().block(Block::default().borders(Borders::ALL).title(" TRÁFICO DE RED (SIMULADO KB/S) ")).data(&net_vec).style(Style::default().fg(Color::Yellow)), area);
}

fn render_logs(f: &mut Frame, app: &App, area: Rect) {
    let rows: Vec<Row> = app.logs.iter().map(|(tag, msg, color)| {
        Row::new(vec![tag.clone(), msg.clone()]).style(Style::default().fg(*color))
    }).collect();

    let table = Table::new(rows, [Constraint::Length(10), Constraint::Min(0)])
        .header(Row::new(vec!["TIPO", "MENSAJE"]).style(Style::default().fg(Color::White).add_modifier(Modifier::BOLD)))
        .block(Block::default().borders(Borders::ALL).title(" EVENTOS RECIENTES ").border_type(BorderType::Rounded));
    f.render_widget(table, area);
}
