use std::fs;

use glam::vec2;
use image::Rgb;
use rand::RngExt;
use sfm::{
    Field, FieldBuilder, PedestrianSpawnSpec, Simulator,
    shape::{Line, Rect},
    visualizer::{Visualizer, VisualizerConfig},
};

fn prepare_field() -> Field {
    let mut builder = FieldBuilder::new(vec2(20.0, 5.0), 0.15);

    // 障害物の配置
    builder.add_obstacle(Rect::new(vec2(0.0, 0.0), vec2(20.0, 1.0)));
    builder.add_obstacle(Rect::new(vec2(0.0, 4.0), vec2(20.0, 5.0)));

    for i in 0..1 {
        builder.add_obstacle(Rect::new(
            vec2(9.5, 1.0 + 3.0 / 3.0 * (2 * i + 1) as f32),
            vec2(10.5, 1.0 + 3.0 / 3.0 * (2 * i + 2) as f32),
        ));
    }

    // 目的地の配置
    builder.add_waypoint(0, Line::new(vec2(1.0, 1.0), vec2(1.0, 4.0)), Some(Rgb([0, 0, 255])));
    builder.add_waypoint(1, Line::new(vec2(19.0, 1.0), vec2(19.0, 4.0)), Some(Rgb([255, 0, 0])));

    builder.build()
}

fn main() {
    let field = prepare_field();
    let mut simulator = Simulator::new(field);
    let mut visualizer = Visualizer::new(VisualizerConfig::default());

    let mut rng = rand::rng();

    for step in 0..600 {
        if step % 20 == 0 {
            let position = vec2(1.0, 1.5 + 2.0 * rng.random::<f32>());
            simulator.spawn_pedestrian(PedestrianSpawnSpec {
                position,
                target_id: 1,
                color: Some(Rgb([255, 0, 0])),
                ..Default::default()
            });

            let position = vec2(19.0, 1.5 + 2.0 * rng.random::<f32>());
            simulator.spawn_pedestrian(PedestrianSpawnSpec {
                position,
                target_id: 0,
                color: Some(Rgb([0, 0, 255])),
                ..Default::default()
            });
        }

        simulator.tick();
        visualizer.push_animation_frame(&simulator);
    }

    fs::create_dir_all("output").ok();
    let path = chrono::Local::now()
        .format("output/multi-gaps_%Y-%m-%d_%H-%M-%S.gif")
        .to_string();
    visualizer.save_animation(path).unwrap();
}
