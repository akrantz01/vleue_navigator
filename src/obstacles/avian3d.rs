use avian3d::{dynamics::rigid_body::Sleeping, prelude::Collider};
use bevy::prelude::*;

use crate::updater::CachableObstacle;

use super::{ObstacleSource, parry3d::InnerObstacleSource};

impl ObstacleSource for Collider {
    fn get_polygons(
        &self,
        obstacle_transform: &GlobalTransform,
        navmesh_transform: &Transform,
        up: (Dir3, f32),
    ) -> Vec<Vec<Vec2>> {
        self.shape_scaled()
            .as_typed_shape()
            .get_polygons(obstacle_transform, navmesh_transform, up)
    }
}

pub fn on_sleeping_inserted(trigger: Trigger<OnInsert, Sleeping>, mut commands: Commands) {
    commands.entity(trigger.target()).insert(CachableObstacle);
}

pub fn on_sleeping_removed(trigger: Trigger<OnRemove, Sleeping>, mut commands: Commands) {
    commands
        .entity(trigger.target())
        .remove::<CachableObstacle>();
}
