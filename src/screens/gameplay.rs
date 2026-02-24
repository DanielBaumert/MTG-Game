use bevy::{
    color::palettes::{
        basic::WHITE,
        css::{GREEN, RED},
    },
    input::common_conditions::input_just_pressed,
    prelude::*,
};

use crate::screens::Screen;

const CAMERA_DECAY_RATE: f32 = 2.;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Screen::Gameplay), 
    (spawn_level, setup_instructions));
    app.add_systems(Update, system_move_camera);

}

fn spawn_level(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    println!("Spawning level...");
    commands.spawn((
        Mesh3d(meshes.add(Rectangle::new(40.0, 20.0))),
        MeshMaterial3d(materials.add(Color::from(GREEN))),
    ));

    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, 0.0, 100.0)
            .looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

fn setup_instructions(mut commands: Commands) {
    println!("Move the light with WASD.\nThe camera will smoothly track the light.");
    commands.spawn((
        Text::new("Move the light with WASD.\nThe camera will smoothly track the light."),
        Node {
            position_type: PositionType::Absolute,
            bottom: px(12),
            left: px(12),
            ..default()
        },
    ));
}

fn system_move_camera(
    mut camera: Single<&mut Transform, With<Camera3d>>,
    time: Res<Time>,
    kb_input: Res<ButtonInput<KeyCode>>,
) {
    let mut direction = Vec3::ZERO;

    if kb_input.pressed(KeyCode::KeyW) {
        direction.y += 1.;
    }
    if kb_input.pressed(KeyCode::KeyS) {
        direction.y -= 1.;
    }

    if kb_input.pressed(KeyCode::KeyA) {
        direction.x -= 1.;
    }
    if kb_input.pressed(KeyCode::KeyD) {
        direction.x += 1.;
    }

    let move_delta = direction.normalize_or_zero();

    if move_delta == Vec3::ZERO {
        return;
    }

    // keep the camera's z position unchanged while moving on the x and y axes    
    let move_delta = camera.translation + move_delta;
    camera
        .translation
        .smooth_nudge(&move_delta, CAMERA_DECAY_RATE, time.delta_secs());
}
