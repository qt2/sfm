use crate::simulator::{field::Field, pedestrian::Pedestrian};

pub struct Simulator {
    pub field: Field,
    pub pedestrians: Vec<Pedestrian>,
}

impl Simulator {
    pub fn tick(&mut self) {}
}
