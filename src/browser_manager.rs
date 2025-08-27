use std::collections::HashMap;
use anyhow::{Context, Result};
use futures::future::join_all;
use thirtyfour::common::capabilities::firefox::FirefoxPreferences;
use thirtyfour::PageLoadStrategy;
use thirtyfour::prelude::*;
use tokio::task::JoinHandle;
use crate::parser::{ChatPlatform, ChatUrls};
use crate::twitch::extract_messages;
use crate::youtube::browser_handle::set_livechat_mode_and_extract_messages;
use crate::geckodriver;

pub async fn open_urls_concurrently(chat_urls: Vec<ChatUrls>) -> Result<()> {
    println!("Found {} URLs to open concurrently.", chat_urls.len());

    // Download geckodriver once
    let (geckodriver_path, _temp_dir) = geckodriver::download_geckodriver().await?;

    let tasks: Vec<JoinHandle<Result<()>>> = chat_urls
        .into_iter()
        .map(|chat_url| {
            let geckodriver_path = geckodriver_path.clone();
            tokio::spawn(async move {
                // Start a geckodriver instance for this task
                let geckodriver_handle = geckodriver::start_geckodriver_instance(&geckodriver_path).await?;
                let port = geckodriver_handle.port();

                let mut caps = DesiredCapabilities::firefox();
                caps.set_headless()?;

                let mut prefs = FirefoxPreferences::new();
                // ... (your existing preference settings)
                prefs.set("browser.cache.disk.enable", false)?;
                prefs.set("browser.cache.memory.enable", false)?;
                prefs.set("browser.cache.offline.enable", false)?;
                prefs.set("network.http.use-cache", false)?;
                prefs.set("permissions.default.image", 2)?;
                prefs.set("permissions.default.stylesheet", 1)?;
                prefs.set("dom.ipc.processCount", 1)?;
                prefs.set("media.memory_cache_max_size", 0)?;
                prefs.set("media.memory_cachesize", 0)?;
                prefs.set("gfx.canvas.accelerated", false)?;
                prefs.set("gfx.webrender.all", false)?;
                prefs.set("layers.acceleration.disabled", true)?;
                prefs.set("javascript.options.shared_memory", false)?;
                prefs.set("browser.shell.checkDefaultBrowser", false)?;
                prefs.set("browser.sessionstore.resume_from_crash", false)?;
                prefs.set("browser.startup.page", 0)?;
                prefs.set("browser.startup.homepage", "about:blank")?;
                prefs.set("browser.newtabpage.enabled", false)?;
                prefs.set("browser.tabs.forceHide", true)?;
                prefs.set("network.dns.disablePrefetch", true)?;
                prefs.set("network.predictor.enabled", false)?;
                prefs.set("network.prefetch-next", false)?;
                caps.set_preferences(prefs)?;

                // Set page load strategy to 'eager' to avoid waiting for all resources
                caps.set_page_load_strategy(PageLoadStrategy::Eager)?;

                // Construct WebDriver URL
                let driver_url = format!("http://localhost:{}", port);

                let driver = WebDriver::new(&driver_url, caps)
                    .await
                    .context(format!("Failed to create WebDriver for {}", chat_url.url))?;

                driver
                    .get(&chat_url.url)
                    .await
                    .context(format!("Failed to navigate to {}", chat_url.url))?;

                println!("Successfully opened page: {}", chat_url.url);

                tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;

                match chat_url.platform {
                    ChatPlatform::YouTube => set_livechat_mode_and_extract_messages(&driver, &chat_url.url).await?,
                    ChatPlatform::Twitch => extract_messages(&driver, &chat_url.url).await?,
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