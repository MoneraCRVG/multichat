use serde::Deserialize;

#[derive(Deserialize)]
pub struct YouTube {
    pub livestreams: Vec<String>,
    pub channels: Vec<String>,
}