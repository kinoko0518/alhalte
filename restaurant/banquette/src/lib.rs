use crate::state::StateMachine;

pub mod id;
pub mod state;

pub struct Banquette {
    entropy: u128,
    state: StateMachine,
}
