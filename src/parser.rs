use regex::Regex;
use crate::user_config::UserAccounts;

pub enum ChatPlatform {
    YouTube,
}

pub struct ChatUrls {
    pub url: String,
    pub platform: ChatPlatform,
}

pub fn extract_chat_urls(user_cfg: UserAccounts) -> Vec<ChatUrls> {
    let mut chat_urls: Vec<ChatUrls> = Vec::new();

    if let Some(youtube_cfg) = user_cfg.youtube {
        // Process livestream URLs
        let livestream_urls = extract_livestream_urls(youtube_cfg.livestreams);
        chat_urls.extend(livestream_urls);

        // Process channel identifiers
        let channel_urls = extract_channel_urls(youtube_cfg.channels);
        chat_urls.extend(channel_urls);
    }

    chat_urls
}

fn extract_livestream_urls(inputs: Vec<String>) -> Vec<ChatUrls> {
    let mut results = Vec::new();
    let youtube_regex = build_youtube_regex();

    for input in inputs {
        if let Some(video_id) = extract_video_id(&input, &youtube_regex) {
            let watch_url = format!("https://www.youtube.com/watch?v={}", video_id);
            results.push(ChatUrls {
                url: watch_url,
                platform: ChatPlatform::YouTube,
            });
        }
    }

    results
}

fn extract_channel_urls(inputs: Vec<String>) -> Vec<ChatUrls> {
    let mut results = Vec::new();
    let channel_regex = Regex::new(r"(?i)(?:youtube\.com/(?:c/|channel/|@)|youtu\.be/|^@)").unwrap();

    for input in inputs {
        if let Some(channel_url) = normalize_channel_identifier(&input, &channel_regex) {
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
        ^(?:https?://)?
        (?:www\.)?
        (?:
            youtube\.com/
            (?:
                live/(?P<video_id>[^/?&]+) |
                watch\?v=(?P<video_id2>[^&]+) |
                embed/(?P<video_id3>[^/?&]+) |
                v/(?P<video_id4>[^/?&]+)
            )
            |
            youtu\.be/(?P<video_id5>[^/?&]+)
        )
    "#).unwrap()
}

pub fn extract_video_id(input: &str, regex: &Regex) -> Option<String> {
    if let Some(caps) = regex.captures(input) {
        for i in 1..=5 {
            if let Some(matched) = caps.name(&format!("video_id{}", i)) {
                return Some(matched.as_str().to_string());
            }
        }

        // Fallback: try to extract any video ID-like pattern
        if let Some(fallback_match) = Regex::new(r"[0-9A-Za-z_-]{11}").unwrap().find(input) {
            return Some(fallback_match.as_str().to_string());
        }
    }

    None
}

pub fn normalize_channel_identifier(input: &str, regex: &Regex) -> Option<String> {
    // Remove common prefixes and normalize
    let normalized = regex.replace_all(input, "").to_string();

    if normalized.is_empty() {
        return None;
    }

    // Check if it's a UC ID (starts with UC and has specific length)
    if normalized.starts_with("UC") && normalized.len() >= 24 {
        return Some(format!("https://www.youtube.com/channel/{}/live", normalized));
    }

    // Handle @username format
    if normalized.starts_with('@') {
        return Some(format!("https://www.youtube.com/{}/live", normalized));
    }

    // Default to @ handle format
    Some(format!("https://www.youtube.com/@{}/live", normalized))
}