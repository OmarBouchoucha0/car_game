use bevy::diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin};
use bevy::prelude::*;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Racing Game".into(),
                present_mode: bevy::window::PresentMode::AutoNoVsync,
                ..default()
            }),
            ..default()
        }))
        .add_plugins(FrameTimeDiagnosticsPlugin::default())
        .insert_resource(ClearColor(Color::srgb(0.52, 0.80, 0.92)))
        .init_resource::<CarInput>()
        .init_resource::<GameSpeed>()
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (
                update_fps,
                update_speed_text,
                read_car_input,
                update_speed,
                move_car,
            ),
        )
        .run();
}

#[derive(Component)]
struct Car;

#[derive(Component)]
struct LaneMarking;

#[derive(Component)]
struct FpsText;

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            top: Val::Px(10.0),
            left: Val::Px(10.0),
            ..default()
        })
        .with_child((
            Text::new("FPS: --"),
            TextFont {
                font_size: 24.0,
                ..default()
            },
            TextColor(Color::WHITE),
            FpsText,
        ));

    commands.spawn((
        DirectionalLight {
            illuminance: 10_000.0,
            shadows_enabled: true,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.8, 0.4, 0.0)),
    ));

    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(10.0, 0.1, 500.0))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.2, 0.2, 0.2),
            ..default()
        })),
        Transform::from_xyz(0.0, -0.05, -200.0),
    ));

    let marking_material = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        ..default()
    });

    for i in 0..20 {
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(0.2, 0.11, 2.0))),
            MeshMaterial3d(marking_material.clone()),
            Transform::from_xyz(0.0, 0.0, -(i as f32) * 20.0),
            LaneMarking,
        ));
    }

    let car_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.8, 0.1, 0.1),
        ..default()
    });
    let wheel_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.1, 0.1, 0.1),
        ..default()
    });

    commands
        .spawn((
            Mesh3d(meshes.add(Cuboid::new(1.8, 0.6, 3.5))),
            MeshMaterial3d(car_material.clone()),
            Transform::from_xyz(0.0, 0.4, 0.0),
            Car,
        ))
        .with_children(|parent| {
            // Cabin
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(1.4, 0.5, 2.0))),
                MeshMaterial3d(car_material.clone()),
                Transform::from_xyz(0.0, 0.55, -0.2),
            ));

            // Wheels (FL, FR, RL, RR)
            let wheel_mesh = meshes.add(Cylinder::new(0.35, 0.3));
            let wheel_positions = [
                Vec3::new(-1.05, -0.2, 1.2),
                Vec3::new(1.05, -0.2, 1.2),
                Vec3::new(-1.05, -0.2, -1.2),
                Vec3::new(1.05, -0.2, -1.2),
            ];
            for pos in wheel_positions {
                parent.spawn((
                    Mesh3d(wheel_mesh.clone()),
                    MeshMaterial3d(wheel_material.clone()),
                    Transform::from_translation(pos)
                        .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
                ));
            }
            parent.spawn((
                Camera3d::default(),
                Transform::from_xyz(0.0, 4.0, 10.0).looking_at(Vec3::new(0.0, 0.0, -5.0), Vec3::Y),
            ));
        });

    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            top: Val::Px(40.0),
            left: Val::Px(10.0),
            ..default()
        })
        .with_child((
            Text::new("Speed: 0"),
            TextFont {
                font_size: 24.0,
                ..default()
            },
            TextColor(Color::WHITE),
            SpeedText,
        ));
}

fn update_fps(diagnostics: Res<DiagnosticsStore>, mut query: Query<&mut Text, With<FpsText>>) {
    let Ok(mut text) = query.single_mut() else {
        return;
    };

    if let Some(fps) = diagnostics
        .get(&FrameTimeDiagnosticsPlugin::FPS)
        .and_then(|d| d.smoothed())
    {
        **text = format!("FPS: {fps:.1}");
    }
}

#[derive(Resource, Default)]
struct CarInput {
    steering: f32, // -1 left, +1 right
    throttle: f32, // 0 to 1
}

fn read_car_input(keys: Res<ButtonInput<KeyCode>>, mut input: ResMut<CarInput>) {
    input.steering = 0.0;
    input.throttle = 0.0;

    if keys.pressed(KeyCode::ArrowLeft) || keys.pressed(KeyCode::KeyA) {
        input.steering = -1.0;
    }
    if keys.pressed(KeyCode::ArrowRight) || keys.pressed(KeyCode::KeyD) {
        input.steering = 1.0;
    }
    if keys.pressed(KeyCode::ArrowUp) || keys.pressed(KeyCode::KeyW) {
        input.throttle = 1.0;
    }
    if keys.pressed(KeyCode::ArrowDown) || keys.pressed(KeyCode::KeyS) {
        input.throttle = -1.0;
    }
}

fn move_car(
    input: Res<CarInput>,
    speed: Res<GameSpeed>,
    mut query: Query<&mut Transform, With<Car>>,
    time: Res<Time>,
) {
    let Ok(mut transform) = query.single_mut() else {
        return;
    };
    let steer_speed = 10.0;

    transform.translation.z -= input.throttle * speed.current * time.delta_secs();
    transform.translation.x += input.steering * steer_speed * time.delta_secs();
}

#[derive(Resource)]
struct GameSpeed {
    current: f32,
    max: f32,
    acceleration: f32,
}

impl Default for GameSpeed {
    fn default() -> Self {
        Self {
            current: 0.0,
            max: 500.0,
            acceleration: 1.0,
        }
    }
}

fn update_speed(mut speed: ResMut<GameSpeed>, input: Res<CarInput>, time: Res<Time>) {
    if input.throttle > 0.0 {
        let remaining = speed.max - speed.current;
        speed.current += remaining * speed.acceleration * time.delta_secs();
        speed.current = speed.current.min(speed.max);
    } else if input.throttle < 0.0 {
        speed.current -= speed.acceleration * 4.0 * time.delta_secs();
        speed.current = speed.current.max(0.0);
    } else {
        speed.current -= speed.acceleration * time.delta_secs();
        speed.current = speed.current.max(0.0);
    }
}

#[derive(Component)]
struct SpeedText;
fn update_speed_text(speed: Res<GameSpeed>, mut query: Query<&mut Text, With<SpeedText>>) {
    let Ok(mut text) = query.single_mut() else {
        return;
    };
    **text = format!("Speed: {:.1}", speed.current);
}
