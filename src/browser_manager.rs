use anyhow::{Context, Result};
use futures::future::join_all;
use thirtyfour::prelude::*;
use tokio::task::JoinHandle;
use crate::parser::{ChatPlatform, ChatUrls};
use crate::youtube::browser_handle::set_livechat_mode_and_extract_messages;

pub async fn open_urls_concurrently(chat_urls: Vec<ChatUrls>) -> Result<()> {
    println!("Found {} URLs to open concurrently.", chat_urls.len());

    let tasks: Vec<JoinHandle<Result<()>>> = chat_urls
        .into_iter()
        .map(|chat_url| {
            tokio::spawn(async move {
                let caps = DesiredCapabilities::firefox();
                let driver = WebDriver::new("http://localhost:4444", caps)
                    .await
                    .context(format!("Failed to create WebDriver for {}", chat_url.url))?;

                driver
                    .get(&chat_url.url)
                    .await
                    .context(format!("Failed to navigate to {}", chat_url.url))?;

                println!("Successfully opened page: {}", chat_url.url);

                tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;                
                // TODO: Add content capture logic here
                // let page_source = driver.source().await?;
                match chat_url.platform {
                    ChatPlatform::YouTube => set_livechat_mode_and_extract_messages(&driver, &chat_url.url).await?,
                }
                driver
                    .quit()
                    .await
                    .context(format!("Failed to quit WebDriver session for {}", chat_url.url))?;

                Ok(())
            })
        })
        .collect();

    let results = join_all(tasks).await;

    for result in results {
        match result {
            Ok(Ok(_)) => (),
            Ok(Err(e)) => eprintln!("Browser task failed: {e:?}"),
            Err(e) => eprintln!("Tokio task failed: {e:?}"),
        }
    }

    println!("All browser tasks completed");
    Ok(())
}