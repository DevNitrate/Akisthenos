use nannou::glam::Vec2;
use nannou_egui::Egui;

pub struct Model {
    pub head: f32,
    pub arms: f32,
    pub torso: f32,
    pub legs: f32,
    pub weight: f32,
    pub angle: f32,
    pub offset: Vec2,
    pub egui: Egui,
    pub shoulder_torque: f32,
}

impl Model {
    pub fn new(
        head: f32,
        arms: f32,
        torso: f32,
        legs: f32,
        weight: f32,
        angle: f32,
        egui: Egui,
    ) -> Self {
        Model {
            head,
            arms,
            torso,
            legs,
            weight,
            angle,
            offset: Vec2::new(0.0, 0.0),
            egui,
            shoulder_torque: 0.0,
        }
    }
}
