use azalea::{Client, Event};
use tracing::info;

use crate::bridge::state::State;

pub async fn handle(bot: Client, event: Event, state: State) -> eyre::Result<()> {
    match event {
        Event::Chat(m) => {
            let mut messages_received = state.messages_received.lock().await;
            *messages_received += 1;
            println!("#{messages_received}: {}", m.message().to_ansi());
            // messages_received gets implicitly unlocked here because it's dropped
        }
        Event::Spawn => {
            info!("Logged into 'mc.hypixel.net:25565'!");
            info!("Attempting to limbo...");
            bot.chat("/limbo");
        }
        _ => {}
    }

    Ok(())
}
