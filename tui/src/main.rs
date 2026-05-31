use ratatui::{
    backend::CrosstermBackend,
    crossterm::{
        event::{self, Event, KeyCode},
        execute,
        terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
    },
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Gauge, List, ListItem, Paragraph, Wrap},
    Frame, Terminal,
};
use std::{io, time::Duration};
use qrsdk_terminal::data;
use qrsdk_terminal::analysis;
use qrsdk_core::types::*;
use qrsdk_core::enums::*;

struct App {
    analysis: Option<QuantAnalysis>,
    symbol: String,
    running: bool,
    last_update: String,
}

impl App {
    fn new() -> Self {
        Self {
            analysis: None,
            symbol: "EURUSD".to_string(),
            running: true,
            last_update: "—".to_string(),
        }
    }

    fn run_analysis(&mut self) {
        let bars = 200;
        let data = data::generate_synthetic(bars, 1.1000, 0.01);
        match analysis::run_analysis(&self.symbol, &data) {
            Ok(result) => {
                self.last_update = format!("{} bars @ {}", bars,
                    data.last().map(|b| b.timestamp).unwrap_or(0));
                self.analysis = Some(result);
            }
            Err(e) => {
                self.last_update = format!("Error: {}", e);
            }
        }
    }
}

fn main() -> io::Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut app = App::new();
    app.run_analysis();

    while app.running {
        terminal.draw(|f| ui(f, &app))?;

        if event::poll(Duration::from_millis(250))? {
            if let Event::Key(key) = event::read()? {
                match key.code {
                    KeyCode::Char('q') | KeyCode::Esc => app.running = false,
                    KeyCode::Char('r') => app.run_analysis(),
                    KeyCode::Right => {
                        // Next symbol in rotation
                        let symbols = ["EURUSD", "GBPUSD", "USDJPY", "BTCUSD", "XAUUSD"];
                        if let Some(pos) = symbols.iter().position(|&s| s == app.symbol) {
                            app.symbol = symbols[(pos + 1) % symbols.len()].to_string();
                        }
                        app.run_analysis();
                    }
                    _ => {}
                }
            }
        }
    }

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    Ok(())
}

fn ui(f: &mut Frame, app: &App) {
    let area = f.area();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),   // header
            Constraint::Length(5),   // overview
            Constraint::Min(8),      // engine results
            Constraint::Length(3),   // quant score
            Constraint::Length(3),   // footer
        ])
        .split(area);

    // Header
    let header = Block::default()
        .title(" QRSDK Terminal Dashboard ")
        .borders(Borders::ALL)
        .style(Style::default().fg(Color::Cyan));
    let header_text = Paragraph::new(Line::from(vec![
        Span::styled(" v0.1.0 ", Style::default().fg(Color::DarkGray)),
        Span::raw("| "),
        Span::styled("Symbol: ", Style::default().fg(Color::Gray)),
        Span::styled(&app.symbol, Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
        Span::raw(" | "),
        Span::styled("[r]efresh", Style::default().fg(Color::DarkGray)),
        Span::raw(" "),
        Span::styled("[→]next", Style::default().fg(Color::DarkGray)),
        Span::raw(" "),
        Span::styled("[q]uit", Style::default().fg(Color::DarkGray)),
    ])).block(header).wrap(Wrap { trim: false });
    f.render_widget(header_text, chunks[0]);

    // Overview
    if let Some(a) = &app.analysis {
        let overview = Block::default()
            .title(" Market Overview ")
            .borders(Borders::ALL);
        let overview_text = Paragraph::new(Line::from(vec![
            Span::styled(format!("Regime: "), Style::default().fg(Color::Gray)),
            regime_span(&a.market_regime),
            Span::raw("  |  "),
            Span::styled(format!("Bias: "), Style::default().fg(Color::Gray)),
            bias_span(&a.trade_bias),
            Span::raw("  |  "),
            Span::styled(format!("Decision: "), Style::default().fg(Color::Gray)),
            decision_span(&a.decision.decision, a.decision.confidence),
            Span::raw("  |  "),
            Span::styled(format!("Last"), Style::default().fg(Color::DarkGray)),
            Span::raw(&app.last_update),
        ])).block(overview).wrap(Wrap { trim: false });
        f.render_widget(overview_text, chunks[1]);
    }

    // Engine results
    if let Some(a) = &app.analysis {
        let engine_block = Block::default()
            .title(" Engine Analysis ")
            .borders(Borders::ALL);
        let engine_items = vec![
            engine_line("Trend", a.trend.direction.as_str(), a.trend.confidence, &a.trend.reasons),
            engine_line("Strength", a.trend_strength.strength.as_str(), a.trend_strength.score, &a.trend_strength.reasons),
            engine_line("Momentum", a.momentum.state.as_str(), a.momentum.score, &a.momentum.reasons),
            engine_line("Volatility", a.volatility.level.as_str(), a.volatility.score, &a.volatility.reasons),
            engine_line("Institutional", a.institutional.bias.as_str(), a.institutional.score, &a.institutional.reasons),
        ];
        let engine_list = List::new(engine_items).block(engine_block);
        f.render_widget(engine_list, chunks[2]);
    }

    // Quant Score
    if let Some(a) = &app.analysis {
        let score_block = Block::default()
            .title(" Quant Score ")
            .borders(Borders::ALL);
        let score = (a.quant_score.total / 100.0) as f64;
        let gauge = Gauge::default()
            .block(score_block)
            .gauge_style(Style::default().fg(score_color(a.quant_score.total)))
            .percent(score as u16)
            .label(format!("{:.1}/100", a.quant_score.total));
        f.render_widget(gauge, chunks[3]);
    }

    // Footer
    let footer = Block::default()
        .title(" Controls ")
        .borders(Borders::ALL)
        .style(Style::default().fg(Color::DarkGray));
    let footer_text = Paragraph::new(
        " [q] quit | [r] refresh | [→] cycle symbol | Dashboard auto-updates every 5s"
    ).block(footer);
    f.render_widget(footer_text, chunks[4]);
}

fn engine_line<'a>(label: &'a str, value: &'a str, score: f64, reasons: &'a [String]) -> ListItem<'a> {
    let color = if score >= 60.0 { Color::Green }
        else if score >= 40.0 { Color::Yellow }
        else { Color::Red };

    let reason = reasons.last().map(|r| r.as_str()).unwrap_or("");
    let content = Line::from(vec![
        Span::styled(format!("{:14}", label), Style::default().fg(Color::Cyan)),
        Span::styled(format!("{:20}", value), Style::default().fg(color).add_modifier(Modifier::BOLD)),
        Span::styled(format!("({:3.0})", score), Style::default().fg(Color::DarkGray)),
        Span::raw("  "),
        Span::styled(reason, Style::default().fg(Color::Gray)),
    ]);
    ListItem::new(content)
}

fn regime_span(regime: &MarketRegime) -> Span<'static> {
    let (s, c) = match regime {
        MarketRegime::Trending => ("Trending", Color::Green),
        MarketRegime::Ranging => ("Ranging", Color::Yellow),
        MarketRegime::Volatile => ("Volatile", Color::Red),
        MarketRegime::Quiet => ("Quiet", Color::Blue),
    };
    Span::styled(s, Style::default().fg(c).add_modifier(Modifier::BOLD))
}

fn bias_span(bias: &TradeBias) -> Span<'static> {
    let (s, c) = match bias {
        TradeBias::Buy => ("Buy", Color::Green),
        TradeBias::Sell => ("Sell", Color::Red),
        TradeBias::Neutral => ("Neutral", Color::Yellow),
    };
    Span::styled(s, Style::default().fg(c).add_modifier(Modifier::BOLD))
}

fn decision_span(decision: &Decision, conf: f64) -> Span<'static> {
    let (s, c) = match decision {
        Decision::Buy => ("BUY", Color::Green),
        Decision::Sell => ("SELL", Color::Red),
        Decision::Hold => ("HOLD", Color::Yellow),
    };
    Span::styled(format!("{} ({:.0}%)", s, conf),
        Style::default().fg(c).add_modifier(Modifier::BOLD))
}

fn score_color(score: f64) -> Color {
    if score >= 60.0 { Color::Green }
    else if score >= 40.0 { Color::Yellow }
    else { Color::Red }
}
