use glam::Vec2;

pub const TIME_STEP: f32 = 0.1;

use crate::{
    PedestrianStatus,
    field::Field,
    pedestrian::{Pedestrian, PedestrianSpawnSpec, PedestrianUpdate},
};

/// シミュレータ
pub struct Simulator {
    pub field: Field,
    pub pedestrians: Vec<Pedestrian>,
    pedestrian_counter: u32,
}

impl Simulator {
    pub fn new(field: Field) -> Self {
        Simulator {
            field,
            pedestrians: Vec::new(),
            pedestrian_counter: 0,
        }
    }

    /// フィールドデータを更新
    pub fn set_field(&mut self, field: Field) {
        self.field = field;
    }

    /// 歩行者を生成
    pub fn spawn_pedestrian(&mut self, spec: PedestrianSpawnSpec) -> u32 {
        let id = self.pedestrian_counter;
        let pedestrian = Pedestrian::from_spawn_spec(spec, id);
        self.pedestrians.push(pedestrian);
        self.pedestrian_counter += 1;

        id
    }

    /// フレームを1ステップ更新
    pub fn tick(&mut self) {
        let updates: Vec<PedestrianUpdate> = self
            .pedestrians
            .iter()
            .map(|p| {
                if p.status != PedestrianStatus::Active {
                    return PedestrianUpdate {
                        position: p.position,
                        velocity: p.velocity,
                    };
                }

                // 目的地への加速項の計算
                let gradient = self.field.gradient_to_waypoint(p.target_id, p.position);
                let desired_direction = -gradient.normalize_or_zero();
                let destination_force = (p.desired_speed * desired_direction - p.velocity) / 0.5;

                let mut pedestrian_force = Vec2::ZERO;

                // 他の歩行者との斥力計算
                for p2 in self.pedestrians.iter() {
                    if p2.id == p.id || p2.status != PedestrianStatus::Active {
                        continue;
                    }

                    let diff = p.position - p2.position;
                    let step = p2.velocity * TIME_STEP;
                    let y1 = diff.length();
                    let y2 = (diff - step).length();
                    let b = (0.5 * ((y1 + y2).powi(2) - step.length_squared()).sqrt()).max(1e-3);
                    let nabla_b = ((y1 + y2) / (4.0 * b)) * (diff / y1 + (diff - step) / y2);
                    let raw_force = 2.1 / 0.3 * (-b / 0.3).exp() * nabla_b;

                    // let cos_phi = ((100.0 / 180.0) * PI).cos();
                    let cos_phi = -0.17364818;
                    let direction_to_p2 = -diff / y1;
                    let w = if desired_direction.dot(direction_to_p2) >= cos_phi {
                        1.0
                    } else {
                        0.5
                    };

                    pedestrian_force += w * raw_force;
                }

                // 障害物との斥力計算
                let obstacle_force = {
                    let distance = self.field.distance_to_nearest_obstacle(p.position);
                    let gradient = self.field.gradient_to_obstacles(p.position);
                    let direction = gradient.normalize_or_zero();
                    10.0 / 0.2 * (-distance / 0.2).exp() * direction
                };

                // 次フレームの速度と位置の計算
                let sum_force = destination_force + pedestrian_force + obstacle_force;
                let previous_velocity = p.velocity;
                let velocity = (p.velocity + sum_force * TIME_STEP).clamp_length_max(p.max_speed);
                let position = p.position + 0.5 * (previous_velocity + velocity) * TIME_STEP;

                PedestrianUpdate { position, velocity }
            })
            .collect();

        // 更新の適用
        for (p, update) in self.pedestrians.iter_mut().zip(updates) {
            if p.status == PedestrianStatus::Active {
                p.position = update.position;
                p.velocity = update.velocity;

                if self.field.distance_to_waypoint(p.target_id, p.position) < 0.1 {
                    p.status = PedestrianStatus::Done;
                }
            }
        }
    }
}
