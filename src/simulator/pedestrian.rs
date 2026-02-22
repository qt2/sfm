use glam::Vec2;

#[derive(Debug, Clone)]
pub struct Pedestrian {
    pub id: u32,
    pub status: PedestrianStatus,
    pub position: Vec2,
    pub velocity: Vec2,
    pub target_id: u32,
    pub desired_speed: f32,
    pub max_speed: f32,
}

#[derive(Debug, Clone, Copy)]
pub enum PedestrianStatus {
    Active,
    Done,
}
