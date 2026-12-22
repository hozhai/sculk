use azalea::{Client, Event};
use tracing::info;

use crate::{bridge::state::State, config};

pub async fn handle(bot: Client, event: Event, state: State) -> eyre::Result<()> {
    match event {
        Event::Chat(m) => {
            if config::get().bridge.print_messages_to_console {
                info!("{}", m.content());
                let mut queue = state.message_queue.lock().await;
                queue.push_front(m.content());
            }
        }
        Event::Spawn => {
            let mut client = state.minecraft_client.lock().await;
            *client = Some(bot.clone());

            info!("Logged into 'mc.hypixel.net:25565'!");
            info!("Attempting to limbo...");
            bot.chat("/limbo");
        }
        _ => {}
    }

    Ok(())
}
