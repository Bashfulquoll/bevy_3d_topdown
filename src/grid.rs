use bevy::{
    asset::RenderAssetUsages,
    mesh::{MeshVertexBufferLayoutRef, PrimitiveTopology},
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    reflect::TypePath,
    render::render_resource::{
        AsBindGroup, PolygonMode, RenderPipelineDescriptor, SpecializedMeshPipelineError,
    },
    shader::ShaderRef,
};

use std::collections::HashMap;

#[derive(Resource)]
pub struct GridMap {
    pub tiles: HashMap<IVec3, Entity>,
}

#[derive(Component)]
pub struct GridTile {
    pub coord: IVec3,
}

const SHADER_ASSET_PATH: &str = "shaders/line_material.wgsl";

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
        mut materials: ResMut<Assets<LineMaterial>>,
    ) {
        let grid_size = 100;

        let mut my_lines = Vec::new();

        for x in 0..=grid_size {
            for z in 0..=grid_size {
                let start = Vec3::new(x as f32, 0.0, z as f32);
                let end = Vec3::new(x as f32, 0.0, (z + 1) as f32);
                if z < grid_size {
                    my_lines.push((start, end));
                }
                let start = Vec3::new(x as f32, 0.0, z as f32);
                let end = Vec3::new((x + 1) as f32, 0.0, z as f32);
                if x < grid_size {
                    my_lines.push((start, end));
                }
            }
        }

        commands.spawn((
            Mesh3d(meshes.add(LineList { lines: my_lines })),
            MeshMaterial3d(materials.add(LineMaterial {
                color: LinearRgba::BLUE,
            })),
            Transform::from_xyz(0.0, 0.0, 0.0),
            GlobalTransform::default(),
        ));
    }
}

#[derive(Asset, TypePath, Default, AsBindGroup, Debug, Clone)]
pub struct LineMaterial {
    #[uniform(0)]
    color: LinearRgba,
}

impl Material for LineMaterial {
    fn fragment_shader() -> ShaderRef {
        SHADER_ASSET_PATH.into()
    }

    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        _key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        // This is the important part to tell bevy to render this material as a line between vertices
        descriptor.primitive.polygon_mode = PolygonMode::Line;
        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct LineList {
    lines: Vec<(Vec3, Vec3)>,
}

impl From<LineList> for Mesh {
    fn from(line: LineList) -> Self {
        let vertices: Vec<_> = line.lines.into_iter().flat_map(|(a, b)| [a, b]).collect();
        Mesh::new(
            // This tells wgpu that the positions are list of lines
            // where every pair is a start and end point
            PrimitiveTopology::LineList,
            RenderAssetUsages::RENDER_WORLD,
        )
        // Add the vertices positions as an attribute
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vertices)
    }
}
