use bevy::prelude::*;

// Atlas constants
const TILE_SIZE: u32 = 64; // 64x64 tiles
const WALK_FRAMES: usize = 9; // 9 columns per walking row
const MOVE_SPEED: f32 = 140.0; // pixels per second
const ANIM_DT: f32 = 0.1; // seconds per frame (~10 FPS)


#[derive(Component)]
struct Player; // Moved from main.rs to here

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum Facing {
    Up,
    Left,
    Down,
    Right,
}

// Append these lines of code to player.rs
#[derive(Component, Deref, DerefMut)]
struct AnimationTimer(Timer);

#[derive(Component)]
struct AnimationState {
    facing: Facing,
    moving: bool,
    was_moving: bool,
}

// Append these lines of code to player.rs
pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_systems(Startup, spawn_player)
            .add_systems(Update, (move_player, animate_player));
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct WalkSlice {
    row_index: usize
}

impl WalkSlice {
    fn frame_to_altas_index(&self, frame_idx: usize) -> usize {
        self.row_index * WALK_FRAMES + frame_idx
    }

    fn from_atlas_index(atlas_idx: usize) -> Self {
        let row_index = atlas_idx / WALK_FRAMES;
        assert!([8, 9, 10, 11].contains(&row_index));
        WalkSlice { row_index }
    }

    fn atlas_index_to_frame(&self, atlas_idx: usize) -> usize {
        assert!(*self == WalkSlice::from_atlas_index(atlas_idx));
        atlas_idx % WALK_FRAMES
    }

    fn len(&self) -> usize {
        WALK_FRAMES
    }
}

impl From<Facing> for WalkSlice {
    fn from(facing: Facing) -> Self {
        let row_index = match facing {
            Facing::Up => 8,
            Facing::Left => 9,
            Facing::Down => 10,
            Facing::Right => 11,
        };
        WalkSlice{ row_index }
    }
}

fn dir_to_facing(dir: Vec2) -> Facing {
    if dir.x.abs() > dir.y.abs() {
        if dir.x > 0.0 { Facing::Right } else { Facing::Left }
    } else {
        if dir.y > 0.0 { Facing::Up } else { Facing::Down }
    }
}

fn input_to_dir(input: &ButtonInput<KeyCode>) -> Vec2 {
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
    dir
}

fn spawn_player(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut atlas_layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    // Load the spritesheet and build a grid layout: 64x64 tiles, 9 columns, 12 rows
    let texture = asset_server.load("female_spritesheet.png");
    let layout = atlas_layouts.add(TextureAtlasLayout::from_grid(
        UVec2::splat(TILE_SIZE),
        WALK_FRAMES as u32, // columns used for walking frames
        12,                  // at least 12 rows available
        None,
        None,
    ));

    // Start facing down (towards user), idle on first frame of that row
    let facing = Facing::Down;
    let start_index = WalkSlice::from(facing).frame_to_altas_index(0);

    commands.spawn((
        Sprite::from_atlas_image(
            texture,
            TextureAtlas {
                layout,
                index: start_index,
            },
        ),
        Transform::from_translation(Vec3::ZERO),
        Player,
        AnimationState { facing, moving: false, was_moving: false },
        AnimationTimer(Timer::from_seconds(ANIM_DT, TimerMode::Repeating)),
    ));
}

fn move_player(
    input: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut player: Query<(&mut Transform, &mut AnimationState), With<Player>>,
) {
    let (mut transform, mut anim) = player.single_mut().unwrap();

    let dir = input_to_dir(&input);

    if dir != Vec2::ZERO {
        let delta = dir.normalize() * MOVE_SPEED * time.delta_secs();
        transform.translation.x += delta.x;
        transform.translation.y += delta.y;
        anim.moving = true;
        anim.facing = dir_to_facing(dir);
    } else {
        anim.moving = false;
    }
}


fn animate_player(
    time: Res<Time>,
    mut query: Query<(&mut AnimationState, &mut AnimationTimer, &mut Sprite), With<Player>>,
) {
    let (mut anim, mut timer, mut sprite) = query.single_mut().unwrap();

    let atlas = match sprite.texture_atlas.as_mut() {
        Some(a) => a,
        None => return,
    };

    // Compute the target row and current position in the atlas (column/row within the 9-column row)
    let target_walk = WalkSlice::from(anim.facing);
    let current_walk = WalkSlice::from_atlas_index(atlas.index);
    let mut current_frame = current_walk.atlas_index_to_frame(atlas.index);

    // If the facing changed (or we weren't on a walking row), snap to the first frame of the target row
    if current_walk != target_walk {
        atlas.index = target_walk.frame_to_altas_index(0);
        current_frame = 0;
        timer.reset();
    }

    let just_started = anim.moving && !anim.was_moving;

    if anim.moving {
        if just_started {
            // On tap or movement start, immediately advance one frame for visible feedback
            let next_frame = (current_frame + 1) % target_walk.len();
            atlas.index = target_walk.frame_to_altas_index(next_frame);
            // Restart the timer so the next advance uses a full interval
            timer.reset();
        } else {
            // Continuous movement: advance based on timer cadence
            timer.tick(time.delta());
            if timer.just_finished() {
                let next_frame = (current_frame + 1) % target_walk.len();
                atlas.index = target_walk.frame_to_altas_index(next_frame);
            }
        }
    }

    // Update previous movement state
    anim.was_moving = anim.moving;
}