use std::io::ErrorKind;
use std::{error::Error, fs};

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Style};
use ratatui::widgets::{Block, Paragraph, Widget};
use tui_input::Input;

const APP_DIR_NAME: &str = ".krabbypatty";
const DATABASE_DIR_NAME: &str = "db";
const SECRET_FORMULA_FILE_NAME: &str = ".formula";

#[derive(Default, Clone, PartialEq, Debug)]
pub enum SetupWidgetField {
    #[default]
    Username,
    Password,
    ConfirmPassword,
}

impl SetupWidgetField {
    pub fn next(&self) -> Self {
        match self {
            SetupWidgetField::Username => Self::Password,
            SetupWidgetField::Password => Self::ConfirmPassword,
            SetupWidgetField::ConfirmPassword => Self::Username,
        }
    }
}

#[derive(Default, Clone)]
pub struct SetupWidget {
    // Inputs
    pub username: Input,
    pub password: Input,
    pub confirm_password: Input,

    // Areas
    pub username_area: Rect,
    pub password_area: Rect,
    pub confirm_password_area: Rect,

    // Misc
    pub focussed_field: SetupWidgetField,
}

impl SetupWidget {
    pub fn render_setup_widget(&mut self, _area: Rect, buf: &mut Buffer) {
        let [username_style, password_style, confirm_password_style] = match self.focussed_field {
            SetupWidgetField::Username => [
                Style::new().fg(Color::Yellow).bold(),
                Style::default(),
                Style::default(),
            ],
            SetupWidgetField::Password => [
                Style::default(),
                Style::new().fg(Color::Yellow).bold(),
                Style::default(),
            ],
            SetupWidgetField::ConfirmPassword => [
                Style::default(),
                Style::default(),
                Style::new().fg(Color::Yellow).bold(),
            ],
        };

        Paragraph::new(self.username.value())
            // .style(username_style)
            .block(Block::bordered().style(username_style).title("Username"))
            .render(self.username_area, buf);

        Paragraph::new("*".repeat(self.password.value().chars().count()))
            .style(password_style)
            .block(Block::bordered().title("Password"))
            .render(self.password_area, buf);

        Paragraph::new("*".repeat(self.confirm_password.value().chars().count()))
            .style(confirm_password_style)
            .block(Block::bordered().title("Confirm Password"))
            .render(self.confirm_password_area, buf);
    }
}

impl Widget for SetupWidget {
    fn render(mut self, area: Rect, buf: &mut Buffer)
    where
        Self: Sized,
    {
        self.render_setup_widget(area, buf);
    }
}

/// Get the user's home directory
pub fn get_home_dir() -> Result<Option<String>, homedir::GetHomeError> {
    let home_dir = match homedir::my_home()? {
        Some(path_buffer) => Ok(Some(String::from(
            path_buffer
                .to_str()
                .expect("Failed to convert path buffer to string"),
        ))),
        None => Ok(None),
    };
    home_dir
}

/// Create the directory where the app data is stored
pub fn create_app_directory() -> Result<(), std::io::Error> {
    match get_home_dir() {
        Ok(dir) => fs::create_dir(format!("{}/{}", dir.unwrap(), APP_DIR_NAME))?,
        Err(err) => return Err(std::io::Error::new(ErrorKind::NotFound, err)),
    }
    Ok(())
}

/// Create the database directory where the database lives
pub fn create_database_directory() -> Result<(), std::io::Error> {
    fs::create_dir(format!(
        "{}/db",
        get_app_dir().expect("Failed to create database directory")
    ))?;
    Ok(())
}

pub fn app_dir_exists() -> bool {
    match get_home_dir() {
        Ok(Some(home_dir)) => fs::exists(format!("{}/.krabbypatty", home_dir)).unwrap_or_default(),
        Ok(None) => false,
        Err(_) => panic!("Failed to detect app directory"),
    }
}

pub fn database_dir_exists() -> bool {
    match get_home_dir() {
        Ok(Some(home_dir)) => {
            fs::exists(format!("{}/.krabbypatty/db", home_dir)).unwrap_or_default()
        }
        Ok(None) => false,
        Err(_) => panic!("Failed to detect app directory"),
    }
}

pub fn get_app_dir() -> Result<String, Box<dyn Error>> {
    match get_home_dir()? {
        Some(home) => match fs::exists(format!("{}/{}", home, APP_DIR_NAME)) {
            Ok(_) => return Ok(format!("{}/{}", home, APP_DIR_NAME)),
            Err(_) => panic!("Failed to find app directory"),
        },
        None => panic!("Failed to locate the home directory"),
    }
}

pub fn run_krabbypatty_setup() -> Result<(), std::io::Error> {
    if app_dir_exists() {
        return Ok(());
    }
    create_app_directory()?;
    create_database_directory()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn clean_up() {
        let home_dir = get_home_dir().unwrap().unwrap();
        let full_path = format!("{}/{}", home_dir, APP_DIR_NAME);
        fs::remove_dir_all(&full_path)
            .expect("Failed to clean up after test_create_app_directory()");

        // Verify clean up was successful
        assert!(
            !fs::exists(&full_path)
                .expect("Failed to clean up after testing creat_app_directory()")
        );
    }
    #[test]
    fn test_create_app_directory() {
        let home_dir = get_home_dir().unwrap().unwrap();
        let full_path = format!("{}/{}", home_dir, APP_DIR_NAME);
        // create the directory
        create_app_directory().unwrap();
        assert!(fs::exists(&full_path).unwrap());
        clean_up();
    }

    #[test]
    fn test_create_database_directory() {
        create_app_directory().unwrap();
        create_database_directory().unwrap();

        let result = fs::exists(format!("{}/db", get_app_dir().unwrap())).unwrap();
        assert!(result);
        clean_up();
    }

    #[test]
    fn test_get_app_directory() {
        // Create a test app directory
        create_app_directory().unwrap();
        let test_dir = get_app_dir().unwrap();
        assert!(test_dir.contains("/home"));
        assert!(test_dir.contains(".krabbypatty"));
        clean_up();
    }

    #[test]
    fn test_app_dir_exists() {
        // Create a test app dir
        create_app_directory().unwrap();

        // Check if directory exists (It should)
        assert!(app_dir_exists());

        // Remove test directory
        fs::remove_dir(format!(
            "{}/{}",
            get_home_dir().unwrap().unwrap(),
            APP_DIR_NAME
        ))
        .unwrap();

        // Check if directory was removed
        assert!(!app_dir_exists());
    }

    #[test]
    fn test_database_dir_exists() {
        // Create a test app dir
        create_app_directory().unwrap();

        // Create database dir
        create_database_directory().unwrap();

        // Check if directory exists (It should)
        assert!(database_dir_exists());

        // Remove test directory
        fs::remove_dir_all(format!(
            "{}/{}/{}",
            get_home_dir().unwrap().unwrap(),
            APP_DIR_NAME,
            DATABASE_DIR_NAME
        ))
        .unwrap();

        // Check if directory was removed
        assert!(!database_dir_exists());
        clean_up();
    }

    #[test]
    fn test_setup_widget_field_next() {
        let mut test_setup_widget_field = SetupWidgetField::default();
        assert_eq!(test_setup_widget_field, SetupWidgetField::Username);
        test_setup_widget_field = test_setup_widget_field.next();
        assert_eq!(test_setup_widget_field, SetupWidgetField::Password);
        test_setup_widget_field = test_setup_widget_field.next();
        assert_eq!(test_setup_widget_field, SetupWidgetField::ConfirmPassword);
        test_setup_widget_field = test_setup_widget_field.next();
        assert_eq!(test_setup_widget_field, SetupWidgetField::Username);
    }

    #[test]
    fn test_run_krabbypatty_setup() {
        run_krabbypatty_setup().unwrap();
        assert!(app_dir_exists());
        assert!(database_dir_exists());
        clean_up();
    }
}
