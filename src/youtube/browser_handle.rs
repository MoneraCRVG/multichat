use anyhow::{Context, Result};
use thirtyfour::prelude::*;
use tokio::time::{sleep, Duration};
use std::collections::HashSet;

pub async fn set_livechat_mode_and_extract_messages(
    driver: &WebDriver,
    chat_url: &str,
) -> Result<()> {
    println!("Starting live chat monitoring for: {}", chat_url);

    // 1. Click the dropdown trigger button
    let dropdown_selector = By::Css("tp-yt-paper-button#label.dropdown-trigger");
    let dropdown_button = driver
        .find(dropdown_selector)
        .await
        .context("Failed to find chat mode dropdown")?;

    dropdown_button
        .click()
        .await
        .context("Failed to click chat mode dropdown")?;

    // 2. Wait and click the "Chat ao vivo" option
    sleep(Duration::from_secs(1)).await;

    // Use a more specific selector for the "Chat ao vivo" option
    let live_chat_option = By::Css("tp-yt-paper-item .item:contains('Live chat')");

    // If the above doesn't work, try this alternative approach:
    let live_chat_option = By::XPath(
        "//tp-yt-paper-item[.//div[contains(@class, 'item') and contains(text(), 'Live chat')]]"
    );

    let option_element = driver
        .find(live_chat_option)
        .await
        .context("Failed to find 'Chat ao vivo' option")?;

    option_element
        .click()
        .await
        .context("Failed to click 'Chat ao vivo' option")?;

    // 3. Monitor for new messages
    let mut processed_messages = HashSet::new();
    let message_selector = By::Css("yt-live-chat-text-message-renderer");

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
) -> Result<()> {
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
        processed_messages.insert(id.clone());

        // Remove the element from DOM to reduce memory footprint
        if let Err(e) = driver.execute(
            "arguments[0].remove();",
            vec![element.to_json().unwrap()]
        ).await {
            eprintln!("Failed to remove message element: {:?}", e);
        }
    }

    Ok(())
}