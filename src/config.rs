use serde::Deserialize;
use std::{error::Error, fs, sync::OnceLock};

#[derive(Debug, Deserialize)]
pub struct Config {
    pub branding: Branding,
    pub account: Account,
    pub discord: Discord,
    pub bridge: Bridge,
    pub filter: Filter,
    pub guild_chat: GuildChat,
    pub officer_chat: OfficerChat,
    pub logging: Logging,
    pub permission: Permission,
}

#[derive(Debug, Deserialize)]
pub struct Branding {
    pub name: String,
    pub color: String,
    pub color_fail: String,
}

#[derive(Debug, Deserialize)]
pub struct Account {
    pub email: String,
}

#[derive(Debug, Deserialize)]
pub struct Discord {
    pub guild_id: String,
}

#[derive(Debug, Deserialize)]
pub struct Bridge {
    pub print_messages_to_console: bool,
    pub skycrypted_usernames: bool,
    pub separator: String,
    pub webhook_format: String,
    pub prefix: String,
    pub anonymize_kicker: bool,
}

#[derive(Debug, Deserialize)]
pub struct Filter {
    pub replace_link: bool,
    pub replace_attachment: bool,
    pub replace_discord_string: bool,
}

#[derive(Debug, Deserialize)]
pub struct GuildChat {
    pub channel_id: String,
    pub webhook_url: String,
}

#[derive(Debug, Deserialize)]
pub struct OfficerChat {
    pub enabled: bool,
    pub channel_id: String,
    pub webhook_url: String,
}

#[derive(Debug, Deserialize)]
pub struct Logging {
    pub channel_id: String,
}

#[derive(Debug, Deserialize)]
pub struct Permission {
    pub admin_roles: Vec<String>,
}

static CONFIG: OnceLock<Config> = OnceLock::new();

pub fn init(path: &str) -> Result<(), Box<dyn Error + Send + Sync>> {
    let content = fs::read_to_string(path)?;
    let config: Config = toml::from_str(&content)?;

    CONFIG
        .set(config)
        .map_err(|_| "Config already initialized")?;

    Ok(())
}

pub fn get() -> &'static Config {
    CONFIG.get().expect("Config not initialized")
}
