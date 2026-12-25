use pumpkin_data::entity::EntityType;
use pumpkin_macros::{Event, cancellable};

/// An event that occurs when a projectile is launched.
#[cancellable]
#[derive(Event, Clone)]
pub struct ProjectileLaunchEvent {
    /// The ID of the projectile entity.
    pub entity_id: i32,
    /// The type of the projectile.
    pub entity_type: &'static EntityType,
    /// The ID of the shooter entity if applicable.
    pub shooter_id: Option<i32>,
}

impl ProjectileLaunchEvent {
    #[must_use]
    pub const fn new(
        entity_id: i32,
        entity_type: &'static EntityType,
        shooter_id: Option<i32>,
    ) -> Self {
        Self {
            entity_id,
            entity_type,
            shooter_id,
            cancelled: false,
        }
    }
}
