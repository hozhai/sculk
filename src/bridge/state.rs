use azalea::Client;
use azalea::prelude::Component;
use std::{collections::VecDeque, sync::Arc};
use tokio::sync::Mutex;

#[derive(Default, Clone, Component)]
pub struct State {
    pub message_queue: Arc<Mutex<VecDeque<String>>>,
    pub minecraft_client: Arc<Mutex<Option<Client>>>,
}
