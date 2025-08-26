use regex::Regex;
use crate::user_config::UserAccounts;

#[derive(Clone, Debug)]
pub enum ChatPlatform {
    YouTube,
}

#[derive(Clone, Debug)]
pub struct ChatUrls {
    pub url: String,
    pub platform: ChatPlatform,
}

pub fn extract_chat_urls(user_cfg: UserAccounts) -> Vec<ChatUrls> {
    let mut chat_urls: Vec<ChatUrls> = Vec::new();

    if let Some(youtube_cfg) = user_cfg.youtube {
        // Process livestream URLs (if present)
        if let Some(livestreams) = youtube_cfg.livestreams {
            let livestream_urls = extract_livestream_urls(livestreams);
            chat_urls.extend(livestream_urls);
        }

        // Process channel identifiers (if present)
        if let Some(channels) = youtube_cfg.channels {
            let channel_urls = extract_channel_urls(channels);
            chat_urls.extend(channel_urls);
        }
    }

    chat_urls
}

fn extract_livestream_urls(inputs: Vec<String>) -> Vec<ChatUrls> {
    let mut results = Vec::new();
    let youtube_regex = build_youtube_regex();

    for input in inputs {
        if let Some(video_id) = extract_video_id(&input, &youtube_regex) {
            let chat_url = format!("https://www.youtube.com/live_chat?is_popout=1&v={}", video_id);
            results.push(ChatUrls {
                url: chat_url,
                platform: ChatPlatform::YouTube,
            });
        }
    }

    results
}

fn extract_channel_urls(inputs: Vec<String>) -> Vec<ChatUrls> {
    let mut results = Vec::new();

    for input in inputs {
        if let Some(channel_url) = normalize_channel_identifier(&input) {
            results.push(ChatUrls {
                url: channel_url,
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
    // Regex patterns for different YouTube channel URL formats
    let channel_regex = Regex::new(r#"(?i)(?:https?://)?(?:www\.)?youtube\.com/(?:(c|channel|user|@)(?:/|%2F)([^/&?]+))"#).unwrap();
    let handle_regex = Regex::new(r#"^@([a-zA-Z0-9_-]+)$"#).unwrap();
    let channel_id_regex = Regex::new(r#"^UC[\w-]{22}$"#).unwrap();

    // Try to match channel URLs first
    if let Some(caps) = channel_regex.captures(input) {
        let channel_type = caps.get(1).unwrap().as_str().to_lowercase();
        let identifier = caps.get(2).unwrap().as_str();

        return match channel_type.as_str() {
            "channel" => Some(format!("https://www.youtube.com/channel/{}", identifier)),
            "user" => Some(format!("https://www.youtube.com/user/{}", identifier)),
            "c" | "@" => Some(format!("https://www.youtube.com/@{}", identifier)),
            _ => None,
        };
    }

    // Check if it's a bare handle (starts with @)
    if let Some(caps) = handle_regex.captures(input) {
        let handle = caps.get(1).unwrap().as_str();
        return Some(format!("https://www.youtube.com/@{}", handle));
    }

    // Check if it's a channel ID (starts with UC and has specific format)
    if channel_id_regex.is_match(input) {
        return Some(format!("https://www.youtube.com/channel/{}", input));
    }

    // If it's just a string without special characters, assume it's a handle
    if !input.contains('/') && !input.contains('?') && !input.contains('&') && !input.contains('=') {
        return Some(format!("https://www.youtube.com/@{}", input));
    }

    None
}