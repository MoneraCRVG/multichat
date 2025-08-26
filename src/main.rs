use regex::Regex;
use crate::browser_manager::open_urls_concurrently;

mod user_config;
mod youtube;
pub mod parser;
mod geckodriver;
mod browser_manager;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _geckodriver_handle = geckodriver::start_geckodriver().await?;
    let user_cfg = user_config::read_user_config()?;

    let chat_urls = parser::extract_chat_urls(user_cfg);

    if chat_urls.is_empty() {
        println!("No chat URLs found in config.yml.");
    } else {
        open_urls_concurrently(chat_urls).await?;
    }
    tokio::signal::ctrl_c().await?;
    println!("Ctrl+C received. Shutting down the application.");

    Ok(())
}
