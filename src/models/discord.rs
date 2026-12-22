use crate::bridge::state::State;

pub struct Data {
    pub bridge: State,
}
pub type Error = Box<dyn std::error::Error + Send + Sync>;
pub type Context<'a> = poise::Context<'a, Data, Error>;
