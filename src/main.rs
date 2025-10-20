// A lot (all?) of this code is mostly pulled from Bevy examples to cobble together something
// functional.
// Examples used: Orthographic Camera, 3D scene, physics in fixed timestep.
use std::f32::consts::FRAC_PI_4;
use std::f32::consts::PI;

use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::light::CascadeShadowConfigBuilder;
use bevy::window::{CursorGrabMode, CursorOptions};
use bevy::{
    camera::ScalingMode,
    color::palettes::css::*,
    pbr::wireframe::{NoWireframe, Wireframe, WireframeColor, WireframeConfig, WireframePlugin},
    prelude::*,
    render::{
        RenderPlugin,
        render_resource::WgpuFeatures,
        settings::{RenderCreation, WgpuSettings},
    },
};

mod grid;
use grid::*;

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins.set(RenderPlugin {
                render_creation: RenderCreation::Automatic(WgpuSettings {
                    // WARN this is a native only feature. It will not work with webgl or webgpu
                    features: WgpuFeatures::POLYGON_MODE_LINE,
                    ..default()
                }),
                ..default()
            }),
            // You need to add this plugin to enable wireframe rendering
            WireframePlugin::default(),
        ))
        // Wireframes can be configured with this resource. This can be changed at runtime.
        .insert_resource(WireframeConfig {
            // The global wireframe config enables drawing of wireframes on every mesh,
            // except those with `NoWireframe`. Meshes with `Wireframe` will always have a wireframe,
            // regardless of the global configuration.
            global: false,
            // Controls the default color of all wireframes. Used as the default color for global wireframes.
            // Can be changed per mesh using the `WireframeColor` component.
            default_color: WHITE.into(),
        })
        .init_resource::<DidFixedTimestepRunThisFrame>()
        .init_resource::<CameraSettings>()
        .insert_resource(GridMap {
            tiles: Default::default(),
        })
        .add_systems(Startup, setup)
        .add_systems(Startup, GridMap::draw_grid)
        .add_systems(PreUpdate, clear_fixed_timestep_flag)
        .add_systems(FixedPreUpdate, set_fixed_time_step_flag)
        .add_systems(FixedUpdate, advance_physics)
        .add_systems(
            RunFixedMainLoop,
            (
                (orbit, accumulate_input)
                    .chain()
                    .in_set(RunFixedMainLoopSystems::BeforeFixedMainLoop),
                (
                    clear_input.run_if(did_fixed_timestep_run_this_frame),
                    interpolate_rendered_transform,
                    translate_camera,
                )
                    .chain()
                    .in_set(RunFixedMainLoopSystems::AfterFixedMainLoop),
            ),
        )
        .add_systems(Update, orbit)
        .run();
}

impl Default for CameraSettings {
    fn default() -> Self {
        Self {
            // These values are completely arbitrary, chosen because they seem to produce
            // "sensible" results for this example. Adjust as required.
            orbit_distance: 5.0,
            yaw_speed: 0.004,
        }
    }
}

// A vector which represents the input of the player accumulated over all the frames that ran
// since the last time the physics sim was advanced.
#[derive(Debug, Component, Clone, Copy, PartialEq, Default, Deref, DerefMut)]
struct AccumulatedInput {
    movement: Vec2,
}

// Represents Player velocity in the game.
#[derive(Debug, Component, Clone, Copy, PartialEq, Default, Deref, DerefMut)]
struct Velocity(Vec3);

// This is the actual position of the Player in the game. Its important to note this is 'not' the
// same thing as the Players 'Transform'. The Transform is a visual representation.
#[derive(Debug, Component, Clone, Copy, PartialEq, Default, Deref, DerefMut)]
struct PhysicalTranslation(Vec3);

// The value PhyiscalTranslation had in the last fixed timestep update. We use this to interpolate
// later in the interpolate_rendered_transform function.
#[derive(Debug, Component, Clone, Copy, PartialEq, Default, Deref, DerefMut)]
struct PreviousPhysicalTranslation(Vec3);

#[derive(Debug, Component)]
struct Player;

#[derive(Debug, Resource)]
struct CameraSettings {
    pub orbit_distance: f32,
    pub yaw_speed: f32,
}

/// A simple resource that tells us whether the fixed timestep ran this frame.
#[derive(Resource, Debug, Deref, DerefMut, Default)]
pub struct DidFixedTimestepRunThisFrame(bool);

/// Set up a simple 3D scene
fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut cursor_options: Single<&mut CursorOptions>,
) {
    cursor_options.visible = false;
    cursor_options.grab_mode = CursorGrabMode::Locked;

    commands.spawn((
        Name::new("Camera"),
        Camera3d::default(),
        Projection::from(OrthographicProjection {
            // 12 world units per pixel of window height.
            near: -100.0,
            far: 800.0,
            scaling_mode: ScalingMode::FixedVertical {
                viewport_height: 12.0,
            },
            ..OrthographicProjection::default_3d()
        }),
        Transform::from_xyz(5.0, 5.0, 5.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    // cubes
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::default())),
        MeshMaterial3d(materials.add(Color::srgb(0.8, 0.7, 0.6))),
        Transform::from_xyz(1.5, 0.5, 1.5),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::default())),
        MeshMaterial3d(materials.add(Color::srgb(0.8, 0.7, 0.6))),
        Transform::from_xyz(1.5, 0.5, -1.5),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::default())),
        MeshMaterial3d(materials.add(Color::srgb(0.8, 0.7, 0.6))),
        Transform::from_xyz(-1.5, 0.5, 1.5),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::default())),
        MeshMaterial3d(materials.add(Color::srgb(0.8, 0.7, 0.6))),
        Transform::from_xyz(-1.5, 0.5, -1.5),
    ));

    // A big ol' flat plane to run around on.
    commands.spawn((
        Name::new("Plane"),
        Mesh3d(meshes.add(Plane3d::default().mesh().size(10.0, 10.0))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.82, 0.82, 0.82), // Light gray I think?
            // Turning off culling keeps the plane visible when viewed from beneath.
            cull_mode: None,
            ..default()
        })),
    ));

    commands.spawn((
        Player,
        Transform::from_scale(Vec3::splat(1.0)), // For late: Splat puts the same value across each
        // entry in the vector.
        AccumulatedInput::default(), // ::default() calls the default method for this component.
        // Which zeroes out all its default values. Basically a handy way to 'construct' something
        // with sensible defaults.
        Velocity::default(),
        PhysicalTranslation::default(),
        PreviousPhysicalTranslation::default(),
        Mesh3d(meshes.add(Cylinder::default())),
        MeshMaterial3d(materials.add(Color::srgb(0.8, 0.7, 0.6))),
    ));

    // Add a directional light to act as the sun.
    // Example taken from Bevy 3D Rendering/Lighting example.
    commands.spawn((
        Name::new("Light"),
        DirectionalLight {
            illuminance: light_consts::lux::OVERCAST_DAY, // It is possible to provide a float to
            // control the luminance (AKA the strength of the light), Bevy seems to provide some
            // handy dandy constants that loosely represent day time conditions, eg OVERCAST_DAY is
            // around 1000 lux. According to the Bevy engine docs, lux is used as the metric for
            // measuring the brightness as the directional light effectively affects all surfaces
            // evenly.
            shadows_enabled: true,
            ..default()
        },
        Transform {
            translation: Vec3::new(0.0, 2.0, 0.0),
            rotation: Quat::from_rotation_x(-PI / 4.),
            ..default()
        },
        // The example concentrates the cascades due to having a smaller scene. I have decided here
        // to set it to default, as the graphical vibe I am going for doesn't call for crisp clean
        // shadows, so we can save some resources here.
        CascadeShadowConfigBuilder::default().build(),
    ));
}

fn orbit(
    mut camera: Single<&mut Transform, With<Camera>>,
    camera_settings: Res<CameraSettings>,
    mouse_motion: Res<AccumulatedMouseMotion>,
    player: Single<&Transform, (With<Player>, Without<Camera>)>,
) {
    let delta = mouse_motion.delta;

    let delta_yaw = delta.x * camera_settings.yaw_speed;

    // Obtain the existing Yaw
    let (yaw, _, _) = camera.rotation.to_euler(EulerRot::YXZ);

    // Establish the new yaw. -FRAC_PI_4 provides a good top down view and the roll should never
    // change.
    let pitch = -FRAC_PI_4;
    let roll = 0.0;
    let yaw = yaw + delta_yaw;
    camera.rotation = Quat::from_euler(EulerRot::YXZ, yaw, pitch, roll);

    // Adjust the translation to maintain the correct orientation toward the Player.
    let target = player.translation;
    camera.translation = target - camera.forward() * camera_settings.orbit_distance;
}

fn accumulate_input(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    player: Single<(&mut AccumulatedInput, &mut Velocity)>,
    camera: Single<&Transform, With<Camera>>, // Note to self: The Single<> is a helpful wrapper
                                              // that is effectively looking for an entity that fits that criteria, and only one of them may
                                              // exist. If there is somethig else out there, so there is more than one result, this will
                                              // result in an error to ensure safety. Because we are accessing the mutable values of
                                              // AccumulatedInput and Velocity, it means this function while its running has ownership of
                                              // those values. Lockin any other System from manipulating them whilst it has ownership.
) {
    // Walking speed:
    const SPEED: f32 = 4.0;
    let (mut input, mut velocity) = player.into_inner(); // This line effectively assigns the
    // values that are in the player wrapper, of the concerned components to the variables in the tuple we are
    // declaring here.
    // The below code will reset the input to zero before reading any new input. This happens
    // because it is being consistently read as being continuously pressed by the player.
    input.movement = Vec2::ZERO;
    if keyboard_input.pressed(KeyCode::KeyW) {
        input.movement.y += 1.0;
    }
    if keyboard_input.pressed(KeyCode::KeyS) {
        input.movement.y -= 1.0;
    }
    if keyboard_input.pressed(KeyCode::KeyD) {
        input.movement.x += 1.0;
    }
    if keyboard_input.pressed(KeyCode::KeyA) {
        input.movement.x -= 1.0;
    }

    // This code flattens the camera down onto the ground plane, we need to do this because we are
    // working with a top down camera at an angle. If we were to rotate towards the cameras general
    // direction, left to right would work fine. But when the Player moves forward it would go
    // diagonally down into the ground or back up towards the camera.
    // This solution below flattens the camera onto the ground plan and ignores the vertical y
    // component (the part that is set to 0.0). This paired with the cameras forward and right
    // information gives us the 'flat' plane on the XZ axis to move on.
    // The Bevy example Rempas the Bevy 2D coordinate system to 3D so that Z is equal to input.y
    // As we are attempting to 'fake' 2D here, I have assigned the values as below:
    let camera_forward = camera.forward().normalize();
    let camera_right = camera.right().normalize();

    let forward_flat = Vec3::new(camera_forward.x, 0.0, camera_forward.z).normalize();
    let right_flat = Vec3::new(camera_right.x, 0.0, camera_right.z).normalize();

    // Using the above camera vector information for our flat plane, we can multiply it by our
    // movement input to give us a direction.
    let direction = input.movement.x * right_flat + input.movement.y * forward_flat;

    // Normalize the scale of movement otherwise diagonal movement becomes faster as it would
    // effectively compound the movement values.
    // Normalize_or_zero results in unintended behaviour on gamepads, as the gamepay if it is
    // tilted just slightly on the gamepad, it won't register as the value will be too low.
    velocity.0 = direction.clamp_length_max(1.0) * SPEED;
}

// Reset the flag at the beginning of each frame.
fn clear_fixed_timestep_flag(
    mut did_fixed_timestep_run_this_frame: ResMut<DidFixedTimestepRunThisFrame>,
) {
    did_fixed_timestep_run_this_frame.0 = false;
}

/// Set the flag during each fixed timestep.
fn set_fixed_time_step_flag(
    mut did_fixed_timestep_run_this_frame: ResMut<DidFixedTimestepRunThisFrame>,
) {
    did_fixed_timestep_run_this_frame.0 = true;
}

fn did_fixed_timestep_run_this_frame(
    did_fixed_timestep_run_this_frame: Res<DidFixedTimestepRunThisFrame>,
) -> bool {
    did_fixed_timestep_run_this_frame.0
}

// Clear the input after it was processed in the fixed timestep.
fn clear_input(mut input: Single<&mut AccumulatedInput>) {
    **input = AccumulatedInput::default();
}

// In this System we advance the physics simulation by one fixed timestep. This may run zero or
// multiple times per frame. Because this runs in FixedUpdate, Res<Time> would be Rest<Time<Fixed>>
// automatically. The example is explicit for clarity.
fn advance_physics(
    fixed_time: Res<Time<Fixed>>,
    mut query: Query<(
        &mut PhysicalTranslation,
        &mut PreviousPhysicalTranslation,
        &Velocity,
    )>,
) {
    for (mut current_physical_translation, mut previous_physical_translation, velocity) in
        query.iter_mut()
    {
        previous_physical_translation.0 = current_physical_translation.0;
        current_physical_translation.0 += velocity.0 * fixed_time.delta_secs();
    }
}

fn interpolate_rendered_transform(
    fixed_time: Res<Time<Fixed>>,
    mut query: Query<(
        &mut Transform,
        &PhysicalTranslation,
        &PreviousPhysicalTranslation,
    )>,
) {
    for (mut transform, current_physical_translation, previous_physical_translation) in
        query.iter_mut()
    {
        let previous = previous_physical_translation.0;
        let current = current_physical_translation.0;

        let alpha = fixed_time.overstep_fraction();

        let rendered_translation = previous.lerp(current, alpha);
        transform.translation = rendered_translation;
    }
}

fn translate_camera(
    mut camera: Single<&mut Transform, With<Camera>>,
    player: Single<&Transform, (With<AccumulatedInput>, Without<Camera>)>,
) {
    camera.translation = player.translation;
}
