use serde::Deserialize;
use std::path::PathBuf;

#[derive(Debug, Deserialize, Clone)]
pub struct AppConfig {
    pub wecom: Option<Vec<WecomConfig>>,
    pub dingding: Option<Vec<DingdingConfig>>,
}
#[derive(Debug, Deserialize, Clone)]
pub struct WecomConfig {
    pub key: String,
}
#[derive(Debug, Deserialize, Clone)]
pub struct DingdingConfig {
    pub token: String,
    pub secret: Option<String>,
}

impl AppConfig {
    pub fn load() -> Result<Self, Box<dyn std::error::Error>> {
        let path = PathBuf::from("alpha-bsc-airdrop-notify.toml");
        if !path.exists() {
            return Err(format!("{} path does not exist.", path.display()).into());
        }
        let config_content = std::fs::read_to_string(path)?;
        let config: AppConfig = toml::from_str(&config_content)?;
        Ok(config)
    }

    #[allow(dead_code)]
    pub fn load_from_path(path: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let config_content = std::fs::read_to_string(path)?;
        let config: AppConfig = toml::from_str(&config_content)?;
        Ok(config)
    }
}
