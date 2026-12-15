use azalea::prelude::Component;
use std::sync::Arc;
use tokio::sync::Mutex;

#[derive(Default, Clone, Component)]
pub struct State {
    pub messages_received: Arc<Mutex<usize>>,
}
