use std::collections::HashSet;
use std::time::Duration;
use anyhow::{Context, Result};
use thirtyfour::{By, WebDriver};
use tokio::time::sleep;
pub async fn extract_messages(driver: &WebDriver, chat_url: &str) -> Result<()> {
println!("Starting live chat monitoring for: {}", chat_url);
    let mut processed_messages = HashSet::new();
    let message_selector = By::Css("Layout-sc-1xcs6mc-0");

    loop {
        match try_extract_new_messages(driver, &message_selector, &mut processed_messages).await {
            Ok(()) => sleep(Duration::from_millis(1000)).await,
            Err(e) => {
                eprintln!("Error monitoring messages: {:?}", e);
            break;
            }
        }
    }
    Ok(())
}
async fn try_extract_new_messages(
    driver: &WebDriver,
    selector: &By,
    processed_messages: &mut HashSet<String>,
) -> anyhow::Result<()> {
    let message_elements = driver
        .find_all(selector.clone())
        .await
        .context("Failed to find message elements")?;

    for element in message_elements {
        let id = match element.id().await {
            Ok(Some(id)) => id,
            Ok(None) => continue,
            Err(_) => continue,
        };

        if processed_messages.contains(&id) {
            continue;
        }

        // Extract author name
        let author = match element.find(By::Css("#author-name")).await {
            Ok(el) => match el.text().await {
                Ok(text) => text,
                Err(_) => "Unknown".to_string(),
            },
            Err(_) => "Unknown".to_string(),
        };

        // Extract message text
        let message = match element.find(By::Css("#message")).await {
            Ok(el) => match el.text().await {
                Ok(text) => text,
                Err(_) => "No message".to_string(),
            },
            Err(_) => "No message".to_string(),
        };

        println!("[{}]: {}", author, message);
        processed_messages.insert(id);
    }

    Ok(())
}
