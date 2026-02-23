use glam::Vec2;
use image::Rgb;
use rand_distr::{Distribution, Normal};

#[derive(Debug, Clone)]
pub struct Pedestrian {
    pub id: u32,
    pub status: PedestrianStatus,
    pub position: Vec2,
    pub velocity: Vec2,
    pub target_id: u32,
    pub desired_speed: f32,
    pub max_speed: f32,
    pub color: Option<Rgb<u8>>,
}

impl Pedestrian {
    pub fn from_spawn_spec(spec: PedestrianSpawnSpec, id: u32) -> Self {
        let PedestrianSpawnSpec {
            status,
            position,
            velocity,
            target_id,
            desired_speed,
            max_speed,
            color,
        } = spec;

        Pedestrian {
            id,
            status,
            position,
            velocity,
            target_id,
            desired_speed,
            max_speed,
            color,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PedestrianStatus {
    Active,
    Done,
}

#[derive(Debug, Clone)]
pub struct PedestrianSpawnSpec {
    pub status: PedestrianStatus,
    pub position: Vec2,
    pub velocity: Vec2,
    pub target_id: u32,
    pub desired_speed: f32,
    pub max_speed: f32,
    pub color: Option<Rgb<u8>>,
}

impl Default for PedestrianSpawnSpec {
    fn default() -> Self {
        let mut rng = rand::rng();
        let desired_speed_distr = Normal::new(1.34, 0.26).unwrap();
        let desired_speed = desired_speed_distr.sample(&mut rng);
        let max_speed = 1.3 * desired_speed;

        PedestrianSpawnSpec {
            status: PedestrianStatus::Active,
            position: Vec2::ZERO,
            velocity: Vec2::ZERO,
            target_id: 0,
            desired_speed,
            max_speed,
            color: None,
        }
    }
}

/// 歩行者の各ステップ更新内容
pub struct PedestrianUpdate {
    pub position: Vec2,
    pub velocity: Vec2,
}

impl Default for PedestrianUpdate {
    fn default() -> Self {
        PedestrianUpdate {
            position: Vec2::ZERO,
            velocity: Vec2::ZERO,
        }
    }
}
