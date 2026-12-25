use crate::entity::player::Player;
use pumpkin_data::item_stack::ItemStack;
use pumpkin_macros::Event;
use std::sync::Arc;

/// An event that occurs every time an anvil computes a priced result. Runs under the anvil's screen lock.
#[derive(Event, Clone)]
pub struct PrepareAnvilEvent {
    /// The player using the anvil.
    pub player: Arc<Player>,

    /// The name prepared in the anvil input text field.
    pub rename_text: String,

    /// The repair cost in experience levels.
    pub repair_cost: u32,

    /// The first input, the second input and the result before the "Too Expensive!" check.
    pub items: Box<[ItemStack; 3]>,

    /// Set by a handler to change the cost from which the result is "Too Expensive!" (vanilla 40).
    pub maximum_repair_cost: Option<u32>,
}

impl PrepareAnvilEvent {
    #[must_use]
    pub fn new(
        player: Arc<Player>,
        rename_text: String,
        repair_cost: u32,
        items: [ItemStack; 3],
    ) -> Self {
        Self {
            player,
            rename_text,
            repair_cost,
            items: Box::new(items),
            maximum_repair_cost: None,
        }
    }
}
