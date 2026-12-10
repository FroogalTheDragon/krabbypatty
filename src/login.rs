use crossterm::{
    event::{Event, KeyCode, KeyEvent},
    execute,
};
use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Style},
    widgets::{Block, Padding, Paragraph, Widget},
};
use tui_input::{Input, InputRequest::SetCursor, StateChanged, backend::crossterm::EventHandler};

#[derive(Debug, Default, Clone, PartialEq)]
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

#[derive(Debug, Default, Clone)]
pub struct Login {
    pub username: Input,
    pub password: Input,
    pub username_area: Rect,
    pub password_area: Rect,
    pub focussed_input_field: LoginInputField,
}

impl Login {
    pub fn render_login_fields(&mut self, area: Rect, buf: &mut Buffer) {
        let [username_style, password_style] = match self.focussed_input_field {
            LoginInputField::Username => [Style::new().bg(Color::Green).bold(), Style::default()],
            LoginInputField::Password => [Style::default(), Style::new().bg(Color::Green).bold()],
        };

        Paragraph::new(self.username.value())
            // .style(username_style)
            .block(Block::bordered().style(username_style).title("Username"))
            .render(self.username_area, buf);

        Paragraph::new(self.password.value())
            .style(password_style)
            .block(Block::bordered().title("Password"))
            .render(self.password_area, buf);
    }
}

impl Widget for Login {
    fn render(mut self, area: Rect, buf: &mut Buffer)
    where
        Self: Sized,
    {
        self.render_login_fields(area, buf);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_render_login_fields() {
        let test_login_widget = Login::default();
        dbg!(test_login_widget);
    }

    #[test]
    fn test_login_input_field_next() {
        let mut test_login_field = LoginInputField::default();
        assert_eq!(test_login_field, LoginInputField::Username);
        test_login_field = test_login_field.next();
        assert_eq!(test_login_field, LoginInputField::Password);
        test_login_field = test_login_field.next();
        assert_eq!(test_login_field, LoginInputField::Username);
    }
}
