use crossterm::event::{self, Event::{self}, KeyCode, KeyEventKind};
use ratatui::{DefaultTerminal, prelude::*, widgets::{Block, Paragraph}};

#[derive(Debug, Default)]
pub struct App {
    exit: bool
}

impl App {
    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> std::io::Result<()> {
        while !self.exit {
            terminal.draw(|frame| frame.render_widget(&(*self), frame.area()))?;
            self.handle_input()?;
        }
        Ok(())
    }


    fn handle_input(&mut self) -> std::io::Result<()> {
        match event::read()? {
            Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                match key_event.code {
                    KeyCode::Char('q') => { self.exit = true; },
                    _ => {}
                }
            }, 
            _ => {}
        }
        Ok(())
    }
}

impl Widget for &App {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let layout = Layout::default()
                    .direction(Direction::Vertical)
                    .constraints(vec![Constraint::Percentage(50)]).split(area);

        let block = Block::bordered()
                    .title(Line::from("Proc List").centered())
                    .title_bottom(Line::from(vec![
                            "Quit".into(),
                            "<Q>".bold().blue()
                            ]
                        ).centered()
                    );

        Paragraph::new("This is where the proc list will go")
                    .block(block)
                    .centered()
                    .render(layout[0], buf);
    }
}
