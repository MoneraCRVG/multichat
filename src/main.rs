use regex::Regex;
mod user_config;
mod youtube;
pub mod parser;


#[cfg(test)]
mod tests {
    use regex::Regex;
    use crate::parser::{build_youtube_regex, extract_video_id, normalize_channel_identifier};
    use super::*;

    #[test]
    fn test_video_id_extraction() {
        let regex = build_youtube_regex();
        let test_cases = vec![
            "https://www.youtube.com/live/abc123def45",
            "https://youtube.com/watch?v=abc123def45",
            "https://youtu.be/abc123def45",
            "www.youtube.com/embed/abc123def45",
            "youtube.com/v/abc123def45",
        ];

        for case in test_cases {
            assert_eq!(extract_video_id(case, &regex), Some("abc123def45".to_string()));
        }
    }

    #[test]
    fn test_channel_normalization() {
        let regex = Regex::new(r"(?i)(?:youtube\.com/(?:c/|channel/|@)|youtu\.be/|^@)").unwrap();

        // UC ID conversion
        assert_eq!(
            normalize_channel_identifier("UC12345678901234567890", &regex),
            Some("https://www.youtube.com/channel/UC12345678901234567890/live".to_string())
        );

        // @handle conversion
        assert_eq!(
            normalize_channel_identifier("@examplechannel", &regex),
            Some("https://www.youtube.com/@examplechannel/live".to_string())
        );

        // Regular handle without @
        assert_eq!(
            normalize_channel_identifier("examplechannel", &regex),
            Some("https://www.youtube.com/@examplechannel/live".to_string())
        );
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let user_cfg = user_config::read_user_config()?;

    let chat_urls = parser::extract_chat_urls(user_cfg);

    for chat_url in chat_urls {

    }

    Ok(())

}
