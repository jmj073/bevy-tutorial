use bevy::{math::VectorSpace, prelude::*};

#[derive(Component)]
struct Player;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup)
        .add_systems(Update, move_player)
        .run();
}

fn setup(mut commands: Commands) {
    commands.spawn(Camera2d);

    commands.spawn((
        Text2d::new("@"),
        TextFont {
            font_size: 12.0,
            font: default(),
            ..default()
        },
        TextColor(Color::WHITE),
        Transform::from_translation(Vec3::ZERO),
        Player,
    ));
}

fn move_player(
    input: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut player_transform: Single<&mut Transform, With<Player>>,
) {
    let mut dir = Vec2::ZERO;
    if input.pressed(KeyCode::ArrowLeft) {
        dir -= Vec2::X
    }
    if input.pressed(KeyCode::ArrowRight) {
        dir += Vec2::X
    }
    if input.pressed(KeyCode::ArrowUp) {
        dir += Vec2::Y
    }
    if input.pressed(KeyCode::ArrowDown) {
        dir -= Vec2::Y
    }

    if dir != Vec2::ZERO {
        let speed = 300.0;
        let delta = dir.normalize() * speed * time.delta_secs();
        player_transform.translation.x += delta.x;
        player_transform.translation.y += delta.y;
    }
}