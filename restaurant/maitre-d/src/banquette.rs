use crate::banquette::{channel::ChannelMachine, state::StateMachine};

pub mod channel;
pub mod id;
pub mod state;

pub struct Banquette {
    channel: ChannelMachine,
    state: StateMachine,
}
