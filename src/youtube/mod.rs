pub mod browser_handle;

use serde::Deserialize;

#[derive(Deserialize)]
pub struct YouTube {
    pub livestreams: Option<Vec<String>>,
    pub channels: Option<Vec<String>>,
}