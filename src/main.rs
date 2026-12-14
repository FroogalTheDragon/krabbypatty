mod crypt;
mod db;
mod login;
mod password;
mod setup;
use crate::{
    login::{Login, LoginInputField},
    password::Password,
    setup::SetupWidget,
};
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::{
    DefaultTerminal, Frame,
    layout::{Constraint, Direction, Layout},
    style::{Color, Style},
    widgets::{Block, Clear, List, ListItem, ListState, Paragraph, Widget},
};
use tui_input::{Input, InputRequest};

#[derive(Debug, Default)]
enum InputField {
    #[default]
    Url,
    Username,
    Password,
}

impl InputField {
    fn next(&mut self) -> Self {
        match self {
            InputField::Url => InputField::Username,
            InputField::Username => InputField::Password,
            InputField::Password => InputField::Url,
        }
    }
}

#[tokio::main]
async fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    let terminal = ratatui::init();
    let result = App::new().run(terminal);
    ratatui::restore();
    result
}

/// The main application which holds the state and logic of the application.
#[derive(Default)]
pub struct App {
    focussed_field: InputField,
    /// New password url input field value
    new_pass_url: Input,

    /// New password username field value
    new_pass_username: Input,

    /// New password password field value
    new_pass_pass: Input,

    /// Is the new password pop up being shown?
    show_new_pass_popup: bool,

    /// Saved passwords should mirror database state
    stored_passwords: Vec<Password>,

    /// The current password we have selected
    selected_password: Password,

    /// State of our password list ex. which one we have currently selected
    list_state: ListState,

    /// Login screen custom ratatui widget
    login_screen: Login,

    setup_screen: SetupWidget,

    is_logged_in: bool,

    /// Is the application running?
    running: bool,
}

impl App {
    /// Construct a new instance of [`App`].
    pub fn new() -> Self {
        Self::default()
    }

    /// Run the application's main loop.
    pub fn run(mut self, mut terminal: DefaultTerminal) -> color_eyre::Result<()> {
        self.running = true;
        while self.running {
            terminal.draw(|frame| self.render(frame))?;
            self.handle_crossterm_events()?;
        }

        Ok(())
    }

    pub fn render_newpass_popup(&self, frame: &mut Frame) {
        let width = frame.area().width.max(3) - 3;
        let url_scroll = self.new_pass_url.visual_scroll(width as usize);
        let username_scroll = self.new_pass_username.visual_scroll(width as usize);
        let password_scroll = self.new_pass_pass.visual_scroll(width as usize);
        Block::bordered()
            .title("New Password")
            .render(frame.area(), frame.buffer_mut());
        let centered_area = frame
            .area()
            .centered(Constraint::Percentage(40), Constraint::Ratio(1, 3));
        // clears out any background in the area before rendering the popup

        let [url_area, username_area, password_area] = centered_area.layout(&Layout::new(
            Direction::Vertical,
            [Constraint::Max(3), Constraint::Max(3), Constraint::Max(3)].iter(),
        ));

        // Clear a spot for the pop up
        frame.render_widget(Clear, centered_area);

        let [url_style, username_style, password_style] = match self.focussed_field {
            InputField::Url => [
                Style::new().fg(Color::Yellow).bold(),
                Style::default(),
                Style::default(),
            ],
            InputField::Username => [
                Style::default(),
                Style::new().fg(Color::Yellow).bold(),
                Style::default(),
            ],
            InputField::Password => [
                Style::default(),
                Style::default(),
                Style::new().fg(Color::Yellow).bold(),
            ],
        };

        let url = Paragraph::new(self.new_pass_url.value())
            .block(Block::bordered().title("Url"))
            .style(url_style);
        let username = Paragraph::new(self.new_pass_username.value())
            .block(Block::bordered().title("Username"))
            .style(username_style);
        let password = Paragraph::new(self.new_pass_pass.value())
            .block(Block::bordered().title("Password"))
            .style(password_style);
        frame.render_widget(url, url_area);
        frame.render_widget(username, username_area);
        frame.render_widget(password, password_area);
        // another solution is to use the inner area of the block
        // let inner_area = popup_block.inner(centered_area);
        // frame.render_widget(your_widget, inner_area);

        // Set our cursor position
        match self.focussed_field {
            InputField::Url => {
                let x = self.new_pass_url.visual_cursor().max(url_scroll) - url_scroll + 1;
                frame.set_cursor_position((url_area.x + x as u16, url_area.y + 1));
            }
            InputField::Username => {
                let x = self.new_pass_username.visual_cursor().max(username_scroll)
                    - username_scroll
                    + 1;
                frame.set_cursor_position((username_area.x + x as u16, username_area.y + 1));
            }
            InputField::Password => {
                let x =
                    self.new_pass_pass.visual_cursor().max(password_scroll) - password_scroll + 1;
                frame.set_cursor_position((password_area.x + x as u16, password_area.y + 1));
            }
        }
    }

    pub fn render_password_list(&mut self, frame: &mut Frame) {
        let list: Vec<ListItem> = self
            .stored_passwords
            .iter()
            .map(|password| {
                let text = format!(
                    "Url: {}\nUsername: {}\nPassword: {}",
                    password.url.clone(),
                    password.username.clone(),
                    password.password.clone()
                );
                ListItem::new(text)
            })
            .collect();

        let list_widget = List::new(list)
            .block(Block::bordered().title("Stored Passwords"))
            .highlight_style(Style::new().fg(Color::Yellow))
            .highlight_symbol(">");

        frame.render_stateful_widget(list_widget, frame.area(), &mut self.list_state);
    }

    pub fn render_login_screen(&mut self, frame: &mut Frame) {
        let width = self.login_screen.username_area.width.max(3) - 3;
        let username_scroll = self.login_screen.username.visual_scroll(width as usize);
        let password_scroll = self.login_screen.password.visual_scroll(width as usize);

        let block = Block::bordered()
            .title("Krabbypatty Login")
            .title_bottom("Tab or Enter = Next, Enter = Submit");
        [
            self.login_screen.username_area,
            self.login_screen.password_area,
        ] = block
            .inner(
                frame
                    .area()
                    .centered(Constraint::Percentage(40), Constraint::Ratio(1, 3)),
            )
            .layout(&Layout::new(
                Direction::Vertical,
                [Constraint::Max(3), Constraint::Max(3)].iter(),
            ));

        let x = match self.login_screen.focussed_input_field {
            login::LoginInputField::Username => {
                self.login_screen
                    .username
                    .visual_cursor()
                    .max(username_scroll)
                    - username_scroll
                    + 1
            }
            login::LoginInputField::Password => {
                self.login_screen
                    .password
                    .visual_cursor()
                    .max(password_scroll)
                    - password_scroll
                    + 1
            }
        };

        // Set cursor position based on selected field
        match self.login_screen.focussed_input_field {
            login::LoginInputField::Username => frame.set_cursor_position((
                self.login_screen.username_area.x + x as u16,
                self.login_screen.username_area.y + 1,
            )),
            login::LoginInputField::Password => frame.set_cursor_position((
                self.login_screen.password_area.x + x as u16,
                self.login_screen.password_area.y + 1,
            )),
        }

        frame.render_widget(block, frame.area());
        frame.render_widget(self.login_screen.clone(), frame.area());
    }

    pub fn render_setup_screen(&mut self, frame: &mut Frame) {
        let width = self.setup_screen.username_area.width.max(3) - 3;
        let username_scroll = self.setup_screen.username.visual_scroll(width as usize);
        let password_scroll = self.setup_screen.password.visual_scroll(width as usize);
        let confirm_password_scroll = self
            .setup_screen
            .confirm_password
            .visual_scroll(width as usize);
        let block = Block::bordered().title("Krabbypatty Setup");

        [
            self.setup_screen.username_area,
            self.setup_screen.password_area,
            self.setup_screen.confirm_password_area,
        ] = block
            .inner(
                frame
                    .area()
                    .centered(Constraint::Percentage(50), Constraint::Ratio(1, 4)),
            )
            .layout(&Layout::new(
                Direction::Vertical,
                [Constraint::Max(3), Constraint::Max(3), Constraint::Max(3)].iter(),
            ));

        let x = match self.setup_screen.focussed_field {
            setup::SetupWidgetField::Username => {
                self.setup_screen
                    .username
                    .visual_cursor()
                    .max(username_scroll)
                    - username_scroll
                    + 1
            }
            setup::SetupWidgetField::Password => {
                self.setup_screen
                    .password
                    .visual_cursor()
                    .max(password_scroll)
                    - password_scroll
                    + 1
            }
            setup::SetupWidgetField::ConfirmPassword => {
                self.setup_screen
                    .confirm_password
                    .visual_cursor()
                    .max(confirm_password_scroll)
                    - confirm_password_scroll
                    + 1
            }
        };

        match self.setup_screen.focussed_field {
            setup::SetupWidgetField::Username => frame.set_cursor_position((
                self.setup_screen.username_area.x + x as u16,
                self.setup_screen.username_area.y + 1,
            )),
            setup::SetupWidgetField::Password => frame.set_cursor_position((
                self.setup_screen.password_area.x + x as u16,
                self.setup_screen.password_area.y + 1,
            )),
            setup::SetupWidgetField::ConfirmPassword => frame.set_cursor_position((
                self.setup_screen.confirm_password_area.x + x as u16,
                self.setup_screen.confirm_password_area.y + 1,
            )),
        }

        frame.render_widget(block, frame.area());
        frame.render_widget(self.setup_screen.clone(), frame.area());
    }

    /// Renders the user interface.
    ///
    /// This is where you add new widgets. See the following resources for more information:
    ///
    /// - <https://docs.rs/ratatui/latest/ratatui/widgets/index.html>
    /// - <https://github.com/ratatui/ratatui/tree/main/ratatui-widgets/examples>
    fn render(&mut self, frame: &mut Frame) {
        if setup::app_dir_exists() {
            if self.is_logged_in {
                self.render_password_list(frame);
                if self.show_new_pass_popup {
                    self.render_newpass_popup(frame);
                }
            } else {
                self.render_login_screen(frame);
            }
        } else {
            self.render_setup_screen(frame);
        }
    }

    /// Reads the crossterm events and updates the state of [`App`].
    ///
    /// If your application needs to perform work in between handling events, you can use the
    /// [`event::poll`] function to check if there are any events available with a timeout.
    fn handle_crossterm_events(&mut self) -> color_eyre::Result<()> {
        match event::read()? {
            // it's important to check KeyEventKind::Press to avoid handling key release events
            Event::Key(key) if key.kind == KeyEventKind::Press => {
                self.on_key_event(key)?;
            }
            Event::Mouse(_) => {}
            Event::Resize(_, _) => {}
            _ => {}
        }
        Ok(())
    }

    /// Handle keys while viewing the password list
    pub fn handle_key_password_list(&mut self, key: KeyEvent) {
        match (key.modifiers, key.code) {
            (_, KeyCode::Esc | KeyCode::Char('q'))
            | (KeyModifiers::CONTROL, KeyCode::Char('c') | KeyCode::Char('C')) => self.quit(),
            // Add other key handlers here.
            (_, KeyCode::Up) => self.list_state.select_next(),
            (_, KeyCode::Down) => self.list_state.select_previous(),
            (_, KeyCode::Char('n')) => {
                self.show_new_pass_popup = true;
            }
            _ => {}
        }
    }

    /// Handle the keys while the new password popup is active
    pub fn handle_key_popup(&mut self, key: KeyEvent) {
        match (key.modifiers, key.code) {
            (_, KeyCode::Esc) => self.show_new_pass_popup = false,
            (_, KeyCode::Tab) => self.focussed_field = self.focussed_field.next(),
            _ => match self.focussed_field {
                InputField::Url => {
                    if key.code == KeyCode::Backspace {
                        self.new_pass_url.handle(InputRequest::DeletePrevChar);
                    } else if key.code == KeyCode::Delete {
                        self.new_pass_url.handle(InputRequest::DeleteFromStart);
                    } else {
                        self.new_pass_url
                            .handle(InputRequest::InsertChar(key.code.as_char().unwrap()));
                    }
                }
                InputField::Username => {
                    if key.code == KeyCode::Backspace {
                        self.new_pass_username.handle(InputRequest::DeletePrevChar);
                    } else {
                        self.new_pass_username
                            .handle(InputRequest::InsertChar(key.code.as_char().unwrap()));
                    }
                }
                InputField::Password => {
                    if key.code == KeyCode::Backspace {
                        self.new_pass_pass.handle(InputRequest::DeletePrevChar);
                    } else {
                        self.new_pass_pass
                            .handle(InputRequest::InsertChar(key.code.as_char().unwrap()));
                    }
                }
            },
        }
    }

    /// Handle key events while the setup screen is rendered
    pub fn handle_key_setup_screen(&mut self, key: KeyEvent) {
        match (key.modifiers, key.code) {
            (_, KeyCode::Down) | (_, KeyCode::Tab) => {
                self.setup_screen.focussed_field = self.setup_screen.focussed_field.next()
            }
            (_, KeyCode::Enter) => {
                todo!("Call submit function here")
            } // self.setup_screen_submit(),
            _ => match self.setup_screen.focussed_field {
                setup::SetupWidgetField::Username => match (key.modifiers, key.code) {
                    _ => {
                        self.setup_screen
                            .username
                            .handle(InputRequest::InsertChar(key.code.as_char().unwrap()));
                    }
                },
                setup::SetupWidgetField::Password => {
                    self.setup_screen
                        .password
                        .handle(InputRequest::InsertChar(key.code.as_char().unwrap()));
                }
                setup::SetupWidgetField::ConfirmPassword => {
                    self.setup_screen
                        .confirm_password
                        .handle(InputRequest::InsertChar(key.code.as_char().unwrap()));
                }
            },
        }
    }

    /// Handle the enter key or submit event when the setup screen is rendered
    fn setup_screen_submit() {}

    /// Handle keys when user is not logged in
    pub fn handle_key_login_screen(&mut self, key: KeyEvent) {
        match (key.modifiers, key.code) {
            (_, KeyCode::Esc) | (KeyModifiers::CONTROL, KeyCode::Char('c')) => self.quit(),
            (_, KeyCode::Tab) => {
                self.login_screen.focussed_input_field =
                    self.login_screen.focussed_input_field.next();
            }
            (_, KeyCode::Enter) => {
                // Go to the next input field if user hits enter before end input field
                if self.login_screen.focussed_input_field == LoginInputField::Username {
                    self.login_screen.focussed_input_field =
                        self.login_screen.focussed_input_field.next();
                    return;
                }
                self.is_logged_in = true;
            }
            _ => match self.login_screen.focussed_input_field {
                login::LoginInputField::Username => match (key.modifiers, key.code) {
                    (_, KeyCode::Backspace) => {
                        self.login_screen
                            .username
                            .handle(InputRequest::DeletePrevChar);
                    }
                    _ => {
                        self.login_screen.username.handle(InputRequest::InsertChar(
                            key.code.as_char().unwrap_or_default(),
                        ));
                    }
                },
                login::LoginInputField::Password => match (key.modifiers, key.code) {
                    (_, KeyCode::Backspace) => {
                        self.login_screen
                            .password
                            .handle(InputRequest::DeletePrevChar);
                    }
                    _ => {
                        self.login_screen.password.handle(InputRequest::InsertChar(
                            key.code.as_char().unwrap_or_default(),
                        ));
                    }
                },
            },
        }
    }

    /// Handles general key events and updates the state of [`App`].
    fn on_key_event(&mut self, key: KeyEvent) -> color_eyre::Result<()> {
        match (key.modifiers, key.code) {
            (_, KeyCode::Esc) | (KeyModifiers::CONTROL, KeyCode::Char('c')) => self.quit(),
            _ => match setup::app_dir_exists() {
                true => match (key.modifiers, key.code) {
                    (_, KeyCode::Esc) | (KeyModifiers::CONTROL, KeyCode::Char('c')) => self.quit(),
                    _ => {
                        if self.is_logged_in {
                            match self.show_new_pass_popup {
                                false => {
                                    self.handle_key_password_list(key);
                                }
                                true => {
                                    self.handle_key_popup(key);
                                }
                            }
                        } else {
                            self.handle_key_login_screen(key);
                        }
                    }
                },
                false => self.handle_key_setup_screen(key),
            },
        }
        Ok(())
    }

    /// Set running to false to quit the application.
    fn quit(&mut self) {
        self.running = false;
    }
}
