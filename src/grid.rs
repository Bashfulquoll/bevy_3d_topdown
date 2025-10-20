use bevy::pbr::wireframe::*;
use bevy::prelude::*;
use std::collections::HashMap;

#[derive(Resource)]
pub struct GridMap {
    pub tiles: HashMap<IVec3, Entity>,
}

#[derive(Component)]
pub struct GridTile {
    pub coord: IVec3,
}

impl GridMap {
    pub fn world_to_grid(pos: Vec3) -> IVec3 {
        pos.floor().as_ivec3()
    }

    pub fn grid_to_world(coord: IVec3) -> Vec3 {
        coord.as_vec3()
    }

    pub fn insert(&mut self, coord: IVec3, entity: Entity) {
        self.tiles.insert(coord, entity);
    }

    pub fn get(&self, coord: IVec3) -> Option<Entity> {
        self.tiles.get(&coord).cloned()
    }

    pub fn draw_grid(
        mut commands: Commands,
        mut meshes: ResMut<Assets<Mesh>>,
        mut materials: ResMut<Assets<StandardMaterial>>,
    ) {
        let grid_size = 10;

        for x in 0..grid_size {
            for y in 0..grid_size {
                for z in 0..grid_size {
                    let position = Vec3::new(x as f32, 0.0, z as f32);
                    commands.spawn((
                        Mesh3d(meshes.add(Plane3d::default().mesh().size(1.0, 1.0))),
                        Transform::from_translation(position + 2.0),
                        Wireframe,
                    ));
                }
            }
        }
    }
}
