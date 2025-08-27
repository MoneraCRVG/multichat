use std::time::Duration;
use regex::Regex;
use reqwest::Client;
use crate::user_config::UserAccounts;

#[derive(Clone, Debug)]
pub enum ChatPlatform {
    YouTube,
    Twitch
}

#[derive(Clone, Debug)]
pub struct ChatUrls {
    pub url: String,
    pub platform: ChatPlatform,
}
pub fn build_twitch_regex() -> Regex {
    Regex::new(r#"(?xi)
        (?:https?://)?
        (?:www\.)?
        twitch\.tv/
        (?:
            popout/(?P<username1>[^/]+)/chat |
            (?P<username2>[^/?&]+)(?:/videos)?/?(?:\?.*)?$
        )
    "#).unwrap()
}
// Extract Twitch usernames and generate chat URLs
fn extract_twitch_urls(inputs: Vec<String>, twitch_regex: &Regex) -> Vec<ChatUrls> {
    let mut results = Vec::new();

    for input in inputs {
        if let Some(username) = extract_twitch_username(&input, twitch_regex) {
            let chat_url = format!("https://www.twitch.tv/popout/{}/chat?popout=", username);
            results.push(ChatUrls {
                url: chat_url,
                platform: ChatPlatform::Twitch,
            });
        }
    }

    results
}

// Extract username from various Twitch URL formats
fn extract_twitch_username(input: &str, regex: &Regex) -> Option<String> {
    let input = input.trim();

    // Handle @username format
    if input.starts_with('@') {
        return Some(input[1..].to_string());
    }

    // Handle URL formats using regex
    if let Some(caps) = regex.captures(input) {
        if let Some(username) = caps.name("username") {
            return Some(username.as_str().to_string());
        }
    }

    // Handle plain username (no URL)
    if !input.contains('/') && !input.contains(' ') {
        return Some(input.to_string());
    }

    None
}

// Update the extract_chat_urls function to handle Twitch
pub async fn extract_chat_urls(user_cfg: UserAccounts) -> Vec<ChatUrls> {
    let mut chat_urls: Vec<ChatUrls> = Vec::new();

    let youtube_regex = build_youtube_regex();
    let twitch_regex = build_twitch_regex(); // Add Twitch regex

    if let Some(youtube_cfg) = user_cfg.youtube {
        // Process livestream URLs (if present)
        if let Some(livestreams) = youtube_cfg.livestreams {
            let livestream_urls = extract_livestream_urls(livestreams, &youtube_regex);
            chat_urls.extend(livestream_urls);
        }

    }

    if let Some(twitch_users) = user_cfg.twitch {
        let twitch_urls = extract_twitch_urls(twitch_users, &twitch_regex);
        chat_urls.extend(twitch_urls);
    }

    chat_urls
}
fn extract_livestream_urls(inputs: Vec<String>, youtube_regex: &Regex) -> Vec<ChatUrls> {
    let mut results = Vec::new();

    for input in inputs {
        if let Some(video_id) = extract_video_id(&input, youtube_regex) {
            let chat_url = format!("https://www.youtube.com/live_chat?is_popout=1&v={}", video_id);
            results.push(ChatUrls {
                url: chat_url,
                platform: ChatPlatform::YouTube,
            });
        }
    }

    results
}
pub fn build_youtube_regex() -> Regex {
    // Comprehensive regex for various YouTube URL formats
    Regex::new(r#"(?xi)
        (?:https?://)?
        (?:www\.)?
        (?:
            youtube\.com/
            (?:
                live/(?P<video_id>[^/?&]+) |
                watch\?v=(?P<video_id2>[^&]+) |
                embed/(?P<video_id3>[^/?&]+) |
                v/(?P<video_id4>[^/?&]+) |
                live_chat\?(?:[^&]*&)*v=(?P<video_id5>[^&]+) |
                shorts/(?P<video_id6>[^/?&]+)
            )
            |
            youtu\.be/(?P<video_id7>[^/?&]+)
        )
    "#).unwrap()
}
pub fn extract_video_id(input: &str, regex: &Regex) -> Option<String> {
    if let Some(caps) = regex.captures(input) {
        // Check all named capture groups
        if let Some(m) = caps.name("video_id")
            .or(caps.name("video_id2"))
            .or(caps.name("video_id3"))
            .or(caps.name("video_id4"))
            .or(caps.name("video_id5"))
            .or(caps.name("video_id6"))
            .or(caps.name("video_id7"))
        {
            return Some(m.as_str().to_string());
        }
    }

    // Fallback: check if it's just a video ID (typical YouTube ID format)
    if input.len() == 11 && input.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') {
        return Some(input.to_string());
    }

    None
}


pub fn normalize_channel_identifier(input: &str) -> Option<String> {
    let input = input.trim();
    dbg!(&input);

    if input.is_empty() {
        eprintln!("Input is empty");
        return None;
    }

    // Enhanced regex to capture all supported YouTube channel URL formats
    let channel_regex = Regex::new(r#"(?xi)
        (?:https?://)?            # Optional http/https
        (?:www\.)?                # Optional www
        youtube\.com/             # Domain
        (?:                       # Group for channel type and identifier
            (channel|user|c|@)   # Channel type prefix
            /                    # Separator slash
            ([^/?\s&]+)          # Channel identifier (path segment)
        |
            @([^/?\s&]+)         # Handle format without preceding slash
        )
    "#).unwrap();

    // Regex for standalone handles (e.g., "@handle")
    let handle_regex = Regex::new(r#"^@([a-zA-Z0-9_-]{1,30})$"#).unwrap();

    // Regex for channel IDs (e.g., "UC0xlhf88HhYX1kQ1aJSoF_g")
    let channel_id_regex = Regex::new(r#"^UC[\w-]{22}$"#).unwrap();

    // Try to match against URL patterns
    if let Some(caps) = channel_regex.captures(input) {
        dbg!(&caps);

        if let Some(identifier) = caps.get(2).or_else(|| caps.get(3)) {
            let identifier = identifier.as_str();
            dbg!(&identifier);

            let channel_type = caps.get(1).map(|m| m.as_str().to_lowercase());
            dbg!(&channel_type);

            return match channel_type.as_deref() {
                Some("channel") => {
                    let result = format!("https://www.youtube.com/channel/{}/live", identifier);
                    dbg!(&result);
                    Some(result)
                },
                Some("user") => {
                    let result = format!("https://www.youtube.com/user/{}/live", identifier);
                    dbg!(&result);
                    Some(result)
                },
                Some("c") | Some("@") => {
                    let result = format!("https://www.youtube.com/@{}/live", identifier);
                    dbg!(&result);
                    Some(result)
                },
                _ if caps.get(3).is_some() => {
                    let result = format!("https://www.youtube.com/@{}/live", identifier);
                    dbg!(&result);
                    Some(result)
                },
                _ => {
                    eprintln!("Unknown channel type pattern");
                    None
                },
            };
        }
    } else {
        dbg!("No URL pattern match");
    }

    // Check for standalone handles
    if let Some(caps) = handle_regex.captures(input) {
        dbg!(&caps);
        let result = format!("https://www.youtube.com/@{}", &caps[1]);
        dbg!(&result);
        return Some(result);
    } else {
        dbg!("No standalone handle match");
    }

    // Check for standalone channel IDs
    if channel_id_regex.is_match(input) {
        dbg!("Channel ID match");
        let result = format!("https://www.youtube.com/channel/{}", input);
        dbg!(&result);
        return Some(result);
    } else {
        dbg!("No channel ID match");
    }

    // Fallback: Treat as handle if no special characters are present
    let fallback_regex = Regex::new(r#"^[a-zA-Z0-9_-]{1,30}$"#).unwrap();
    if fallback_regex.is_match(input) {
        dbg!("Fallback handle match");
        let result = format!("https://www.youtube.com/@{}", input);
        dbg!(&result);
        return Some(result);
    } else {
        dbg!("No fallback match");
    }

    eprintln!("No patterns matched for input: {}", input);
    None
}