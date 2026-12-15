use azalea::{ClientBuilder, app::AppExit, protocol::account::Account};
use sculk::{bridge, config};

#[tokio::main]
async fn main() -> AppExit {
    config::init("config.toml").unwrap();

    let account = Account::microsoft(&config::get().account.email)
        .await
        .unwrap();

    ClientBuilder::new()
        .set_handler(bridge::handler::handle)
        .start(account, "mc.hypixel.net:25565")
        .await
}
