mod components;
mod plugins;
mod resources;
pub mod scenarios;
mod utils;

use std::{fs::{File, OpenOptions}, time::Instant};
use clap::{arg, command, Parser};
use csv::Writer;

use bevy::{
    color::palettes::{
        css::{BLACK, RED},
        tailwind::*,
    },
    math::VectorSpace,
    prelude::*,
};
use bevy_prototype_lyon::{
    draw::Fill,
    entity::ShapeBundle,
    path::ShapePath,
    prelude::{tess::path::traits::PathBuilder, ShapeBuilder, ShapeBuilderBase},
};
use components::prelude::*;
use plugins::{
    auto_end_simulation::plugin::AutoEndSimulationPlugin,
    default::plugin::ECSMosDefaultPlugins,
    flow_field_pathfinding::{components::Ordering, plugin::FlowFieldPathfindingPlugin},
    kinematics::plugin::KinematicsPlugin,
    movement_tracking::plugin::TrackingPlugin,
    simple_objective::plugin::SimpleObjective,
    simulation_area::plugin::SimulationAreaPlugin,
    social_foces_model::{
        configuration::{
            ForceConfiguration, MotivationForceComputationStrategy,
            ObstacleForceComputationStrategy, RepulsionForceComputationStrategy,
            SocialForcesModelConfiguration,
        },
        plugin::SocialForcesPlugin,
    },
    start_time::plugin::StartTimePluging,
};
use resources::configuration::*;

use crate::plugins::spawner::{
    components::{Spawner, SpawnerArea, SpawnerDestination, SpawnerSchedule},
    plugin::SpawnerPlugin,
};

#[derive(Resource)]
pub struct TestInterval(pub f32);

#[derive(Parser, Debug)]
#[command(author, version, about)]
struct Args {
    /// Name of the test scenario
    #[arg(short, long)]
    scenario: String,

    /// Interval to test (can be specified multiple times)
    #[arg(short, long)]
    interval: f32,
}

fn main() {
    
    let args = Args::parse();

    let file = OpenOptions::new()
        .append(true)
        .create(true)
        .open("time.csv").unwrap();

    let mut writer = Writer::from_writer(file);

    // Write header

    // Run test for each interval
    let mut app = App::new();
    if args.scenario == "narrow"{
        narrow_opening_app(&mut app, args.interval);
    } else if args.scenario == "corridor" {
        corridor_app(&mut app, args.interval);
    }
    
    let start = Instant::now();
    
    app.run();
    let duration = start.elapsed();
    app.cleanup();
    // Write the result in milliseconds
    writer.write_record(&[
        &args.scenario,
        &args.interval.to_string(),
        &duration.as_secs_f64().to_string()
    ]).unwrap();

    writer.flush().unwrap();
    
}

fn narrow_opening_app(app: &mut App, interval: f32) {
    app.add_plugins(ECSMosDefaultPlugins)
        .add_plugins(KinematicsPlugin)
        .add_plugins(SimpleObjective)
        .add_plugins((SimulationAreaPlugin {
            simulation_area: Rect::from_center_size(Vec2::ZERO, Vec2::new(21., 21.)),
        },))
        .add_plugins(SocialForcesPlugin {
            configuration: SocialForcesModelConfiguration {
                forces: ForceConfiguration {
                    motivation_force: MotivationForceComputationStrategy::FlowFieldPathFinding,
                    obstacle_force: ObstacleForceComputationStrategy::Direct,
                    repulsion_force: RepulsionForceComputationStrategy::Direct,
                    ..Default::default()
                },
                ..Default::default()
            },
            ..Default::default()
        })
        .add_plugins((FlowFieldPathfindingPlugin {
            cell_size: 1. * 0.3,
            ..Default::default()
        },))
        .add_plugins(TrackingPlugin::default())
        .add_plugins(StartTimePluging)
        // .add_plugins(AutoEndSimulationPlugin)
        .add_plugins(SpawnerPlugin)
        .add_systems(Startup, narrow_opening_setup)
        .insert_resource(TestInterval(interval));
}

fn narrow_opening_setup(mut commands: Commands, mut materials: ResMut<Assets<ColorMaterial>>, interval: Res<TestInterval>) {
    commands.insert_resource(SimulationConfiguration::default());

    let objective = commands
        .spawn((
            Objective,
            Ordering(0),
            Shape::Circle(2.),
            MeshMaterial2d(materials.add(Color::from(GREEN_500))),
            Position::from(Vec2::new(21. / 2., 0.0)),
        ))
        .id();

    commands.spawn((
        Spawner,
        Position::from(Vec2::new((-21. / 2.) + 1., 0.)),
        SpawnerArea(Vec2::new(1., 21./2.)),
        SpawnerSchedule {
            start_time: 5000000.,
            end_time: 2000000.,
            interval: interval.0,
            last_spawn: 0.,
        },
        SpawnerDestination(objective),
    ));

    // commands.spawn((
    //     Agent,
    //     Shape::Circle(0.3),
    //     Speed::new(Vec2::new(0.0, 0.)),
    //     MeshMaterial2d(materials.add(Color::from(BLUE_500))),
    //     Position::from(Vec2::new(-10., 0.)),
    //     Destination(objective)
    // ));

    let points = vec![
        Vec2::new(0., 0.),
        Vec2::new(2., 0.),
        Vec2::new(2., 8.),
        Vec2::new(0., 8.),
        Vec2::new(0., 0.),
    ];

    commands.spawn((
        Obstacle,
        Shape::Polygon(points.clone()),
        Position::from(Vec2::new(0., 2.5)),
    ));

    commands.spawn((
        Obstacle,
        Shape::Polygon(points),
        Position::from(Vec2::new(0., -10.5)),
    ));
}

fn corridor_app(app: &mut App,  interval: f32) {
    app.add_plugins(ECSMosDefaultPlugins)
        .add_plugins(KinematicsPlugin)
        .add_plugins(SimpleObjective)
        .add_plugins((SimulationAreaPlugin {
            simulation_area: Rect::from_center_size(Vec2::ZERO, Vec2::new(42., 21.)),
        },))
        .add_plugins(SocialForcesPlugin {
            configuration: SocialForcesModelConfiguration {
                forces: ForceConfiguration {
                    motivation_force: MotivationForceComputationStrategy::FlowFieldPathFinding,
                    obstacle_force: ObstacleForceComputationStrategy::Direct,
                    repulsion_force: RepulsionForceComputationStrategy::Direct,
                    ..Default::default()
                },
                ..Default::default()
            },
            ..Default::default()
        })
        .add_plugins((FlowFieldPathfindingPlugin {
            cell_size: 1. * 0.3,
            ..Default::default()
        },))
        .add_plugins(TrackingPlugin::default())
        .add_plugins(StartTimePluging)
        // .add_plugins(AutoEndSimulationPlugin)
        .add_plugins(SpawnerPlugin)
        .add_systems(Startup, corridor_setup)
        .insert_resource(TestInterval(interval));
}

fn corridor_setup(mut commands: Commands, mut materials: ResMut<Assets<ColorMaterial>>, interval: Res<TestInterval>) {
    commands.insert_resource(SimulationConfiguration::default());

    let paralelogram_height = 7.;

    // let objective_right = commands
    //     .spawn((
    //         Objective,
    //         Ordering(0),
    //         Shape::Circle(2.),
    //         MeshMaterial2d(materials.add(Color::from(GREEN_500))),
    //         Position::from(Vec2::new(42. / 2., 0.0)),
    //     ))
    //     .id();

    let objective_left = commands
        .spawn((
            Objective,
            Ordering(1),
            Shape::Circle(2.),
            MeshMaterial2d(materials.add(Color::from(GREEN_500))),
            Position::from(Vec2::new(-42. / 2. + 4., 0.0)),
        ))
        .id();

    // commands.spawn((
    //     Spawner,
    //     Position::from(Vec2::new((-42. / 2.) + 1., 0.)),
    //     SpawnerArea(Vec2::new(1., 21. / 2.)),
    //     SpawnerSchedule {
    //         start_time: 10.,
    //         end_time: 2000000.,
    //         interval: interval.0,
    //         last_spawn: 0.,
    //     },
    //     SpawnerDestination(objective_right),
    // ));

    commands.spawn((
        Spawner,
        Position::from(Vec2::new((42. / 2.) - 1., 0.)),
        SpawnerArea(Vec2::new(1., 21. / 2.)),
        SpawnerSchedule {
            start_time: 10.,
            end_time: 2000000.,
            interval: interval.0,
            last_spawn: 0.,
        },
        SpawnerDestination(objective_left),
    ));

    let points_top = vec![
        Vec2::new(0., 0.),
        Vec2::new(17., 0.),
        Vec2::new(17. - paralelogram_height, paralelogram_height),
        Vec2::new(-(17. - paralelogram_height), paralelogram_height),
        Vec2::new(-17., 0.),
        Vec2::new(0., 0.),
    ];

    commands.spawn((
        Obstacle,
        Shape::Polygon(points_top.clone()),
        Position::from(Vec2::new(0., -21. / 2.)),
    ));

    let mut points_bottom = vec![
        Vec2::new(0., 0.),
        Vec2::new(17., 0.),
        Vec2::new(17. - paralelogram_height, -paralelogram_height),
        Vec2::new(-(17. - paralelogram_height), -paralelogram_height),
        Vec2::new(-17., 0.),
        Vec2::new(0., 0.),
    ];

    points_bottom.reverse();

    commands.spawn((
        Obstacle,
        Shape::Polygon(points_bottom),
        Position::from(Vec2::new(0., 21. / 2.)),
    ));
}

fn setup(mut commands: Commands, mut materials: ResMut<Assets<ColorMaterial>>) {
    commands.insert_resource(SimulationConfiguration::default());

    let objective = commands
        .spawn((
            Objective,
            Ordering(0),
            Shape::Circle(2.),
            MeshMaterial2d(materials.add(Color::from(RED_500))),
            Position::from(Vec2::new(50., 0.0)),
        ))
        .id();

    commands.spawn((
        Obstacle,
        Shape::Circle(10.),
        MeshMaterial2d(materials.add(Color::from(GRAY_400))),
        Position::from(Vec2::new(15., 0.)),
    ));

    for x in 0..10 {
        for y in 0..10 {
            commands.spawn((
                Agent,
                Shape::Circle(0.3),
                Destination(objective),
                Speed::new(Vec2::new(0.0, 0.)),
                MeshMaterial2d(materials.add(Color::from(BLUE_500))),
                Position::from(Vec2::new(-x as f32, y as f32)),
            ));
        }
    }

    // commands.spawn((
    //     Spawner,
    //     Position::from(Vec2::new(-50., 0.)),
    //     SpawnerArea(Vec2::new(5., 20.)),
    //     SpawnerSchedule{
    //         start_time: 10.,
    //         end_time: 2000000.,
    //         interval: 2.,
    //         last_spawn: 0.,
    //     },
    //     SpawnerDestination(objective)
    // ));

    let points = vec![
        Vec2::new(100., 148.),
        Vec2::new(302.286, 300.),
        Vec2::new(700., 300.),
        Vec2::new(900., 148.),
        Vec2::new(1000., 0.),
        Vec2::new(0., 0.),
        Vec2::new(0., 148.),
        Vec2::new(100., 148.),
    ];

    let mut points: Vec<Vec2> = points.iter().map(|p| p - Vec2::new(500., 0.)).collect();
    points.reverse();

    let points = points.iter().map(|p| p / 10.).collect();
    commands.spawn((
        Obstacle,
        Shape::Polygon(points),
        Position::from(Vec2::new(0., 0.)),
    ));
}
