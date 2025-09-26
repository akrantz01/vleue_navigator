use bevy::prelude::*;
use bevy_rapier2d::prelude::*;

use crate::updater::CachableObstacle;

use super::{ObstacleSource, parry2d::InnerObstacleSource};

impl ObstacleSource for Collider {
    fn get_polygons(
        &self,
        obstacle_transform: &GlobalTransform,
        navmesh_transform: &Transform,
        up: (Dir3, f32),
    ) -> Vec<Vec<Vec2>> {
        vec![
            self.raw
                .as_typed_shape()
                .get_polygons(obstacle_transform, navmesh_transform, up),
        ]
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
