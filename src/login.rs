use crossterm::event::{Event, KeyCode, KeyEvent};
use ratatui::{
    layout::{Constraint, Direction, Layout},
    style::{Color, Style},
    widgets::{Block, Padding, Paragraph, Widget},
};
use tui_input::{Input, StateChanged, backend::crossterm::EventHandler};

#[derive(Default, Clone)]
pub enum LoginInputField {
    #[default]
    Username,
    Password,
}

impl LoginInputField {
    pub fn next(&self) -> Self {
        match self {
            LoginInputField::Username => LoginInputField::Password,
            LoginInputField::Password => LoginInputField::Username,
        }
    }
}

#[derive(Default, Clone)]
pub struct Login {
    pub username: Input,
    pub password: Input,
    pub focussed_input_field: LoginInputField,
}

impl Login {
    pub fn handle_key(&mut self, event: Event) -> color_eyre::Result<()> {
        if event.is_key_press() {
            match event.as_key_press_event() {
                Some(key_event) => match key_event.code {
                    KeyCode::Tab => {
                        self.focussed_input_field = self.focussed_input_field.next();
                    }
                    KeyCode::Enter => {

                    },
                    _ => match self.focussed_input_field {
                        LoginInputField::Username => {
                            self.username
                                .clone()
                                .handle_event(&event)
                                .expect("Failed to handle key event on login screen");
                        }
                        LoginInputField::Password => {
                            self.password
                                .clone()
                                .handle_event(&event)
                                .expect("Failed to password input on login screen");
                        }
                    },
                },
                None => {}
            }
        }
        Ok(())
    }
}

impl Widget for Login {
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer)
    where
        Self: Sized,
    {
        let block = Block::bordered().title("Krabbypatty Login");

        let [username_style, password_style] = match self.focussed_input_field {
            LoginInputField::Username => [Style::new().fg(Color::Yellow), Style::default()],
            LoginInputField::Password => [Style::default(), Style::new().fg(Color::Yellow)],
        };

        let [username_area, password_area] = block
            .inner(area.centered(Constraint::Percentage(40), Constraint::Ratio(1, 3)))
            .layout(&Layout::new(
                Direction::Vertical,
                [Constraint::Max(3), Constraint::Max(3)].iter(),
            ));

        block.render(area, buf);

        Paragraph::new(self.username.value())
            .style(username_style)
            .block(Block::bordered().title("Username"))
            .render(username_area, buf);

        Paragraph::new(self.password.value())
            .style(password_style   )
            .block(Block::bordered().title("Password"))
            .render(password_area, buf);
    }
}
