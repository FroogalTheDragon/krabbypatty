mod app;
mod crypt;
mod db;
mod login;
mod password;
mod setup;
use crate::app::App;


#[tokio::main]
async fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    let terminal = ratatui::init();
    let result = App::new().run(terminal);
    ratatui::restore();
    result
}
