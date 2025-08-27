use std::fs::File;
use std::io::Read;
use serde::Deserialize;
use crate::youtube::YouTube;

#[derive(Deserialize)]
pub struct UserAccounts {
    pub youtube: Option<YouTube>,
    pub twitch: Option<Vec<String>>
}

pub fn read_user_config() -> Result<UserAccounts, Box<dyn std::error::Error>> {
    let path = "config.yml";
    let mut file = File::open(path)?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    let config: UserAccounts = serde_yaml::from_str(&contents)?;
    Ok(config)
}