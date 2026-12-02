mod proc;

use crossterm::event::{self, Event::{self}, KeyCode, KeyEventKind};
use ratatui::{DefaultTerminal, prelude::*, widgets::{Block, Paragraph, Row, Table, TableState}};

#[derive(Debug)]
pub struct App {
    exit: bool,
    table_state: TableState
}

impl App {
    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> std::io::Result<()> {
        while !self.exit {
            terminal.draw(|frame| self.draw(frame))?;
            self.handle_input()?;
        }
        Ok(())
    }

    fn draw(&mut self, frame: &mut Frame) {
        frame.render_widget(self, frame.area());
    }


    fn handle_input(&mut self) -> std::io::Result<()> {
        match event::read()? {
            Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                match key_event.code {
                    KeyCode::Char('q') => { self.exit = true; }
                    KeyCode::Char('j') => { self.table_state.select_next(); }
                    KeyCode::Char('k') => { self.table_state.select_previous(); }
                    _ => {}
                }
            }, 
            _ => {}
        }
        Ok(())
    }

    pub fn new() -> Self {
        let mut list_state = TableState::default();
        list_state.select(Some(0));
        Self {
            exit: false,
            table_state: list_state
        }
    }
}

impl Widget for &mut App {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let layout = Layout::default()
                    .direction(Direction::Vertical)
                    .constraints(vec![Constraint::Percentage(8), Constraint::Percentage(92)])
                    .split(area);

        let block = Block::bordered();

        let lines = vec![
            Line::from("top-rs").bold(),
            Line::from_iter([
                "Quit: ".into(),
                Span::styled("<Q>", Style::new().bold().blue())
            ])

        ];

        Paragraph::new(lines)
                    .centered()
                    .block(block)
                    .centered()
                    .render(layout[0], buf);

        let header = Row::new(["PID", "PPID", "NAME"]);

        let procs = proc::query_procs();

        let mut rows: Vec<Row> = Vec::new();

        for proc in &procs {
            rows.push(proc.into());
        }

        let footer = Row::new(["End"]);

        let widths = [
            Constraint::Percentage(33),
            Constraint::Percentage(33),
            Constraint::Percentage(33)
        ];

        let table = Table::new(rows, widths)
                            .header(header)
                            .footer(footer.italic())
                            .block(Block::bordered())
                            .column_spacing(1)
                            .style(Color::White)
                            .row_highlight_style(Style::new().on_cyan().bold())
                            .column_highlight_style(Color::Gray)
                            .cell_highlight_style(Style::new().reversed().yellow())
                            .highlight_symbol("> ");
        StatefulWidget::render(table, layout[1], buf, &mut self.table_state);
    }
}
