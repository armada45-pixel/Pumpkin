use pumpkin_data::item_stack::ItemStack;
use pumpkin_macros::{Event, cancellable};
use pumpkin_util::math::vector3::Vector3;

/// The item entity an [`EntityPickupItemEvent`] is about.
#[derive(Clone)]
pub struct PickedUpItem {
    pub entity_id: i32,
    pub entity_uuid: uuid::Uuid,
    pub position: Vector3<f64>,
    /// The whole stack on the ground.
    pub stack: ItemStack,
}

/// An event that occurs when an entity picks up an item stack.
#[cancellable]
#[derive(Event, Clone)]
pub struct EntityPickupItemEvent {
    /// The ID of the picking entity.
    pub entity_id: i32,

    /// The registry name of the item.
    pub item_name: String,

    /// The count of items picked up.
    pub count: u8,

    /// The item entity, `None` for XP orbs, arrows and tridents.
    pub item: Option<PickedUpItem>,
}

impl EntityPickupItemEvent {
    #[must_use]
    pub const fn new(
        entity_id: i32,
        item_name: String,
        count: u8,
        item: Option<PickedUpItem>,
    ) -> Self {
        Self {
            entity_id,
            item_name,
            count,
            item,
            cancelled: false,
        }
    }
}
