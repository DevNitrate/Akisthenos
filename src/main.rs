use nannou::{
    App, Draw, Frame,
    color::{WHITE, rgb8},
    draw::{Drawing, primitive},
    event::Update,
    glam::vec2,
    winit::event::WindowEvent,
};
use nannou_egui::{
    Egui,
    egui::{self, Slider},
};

use crate::model::Model;

mod model;

fn main() {
    nannou::app(model)
        .update(update)
        .loop_mode(nannou::LoopMode::Wait)
        .run()
}

fn model(app: &App) -> Model {
    let window = app
        .new_window()
        .raw_event(ui_event)
        .view(view)
        .build()
        .unwrap();
    let egui_window = app.window(window).unwrap();

    let egui = Egui::from_window(&egui_window);

    Model::new(0.3, 0.8, 0.7, 0.7, 63.0, 40.0, egui)
}

fn update(_app: &App, model: &mut Model, _update: Update) {
    let gravity = 9.81;
    let weight = model.weight * gravity;
    let d = (model.head + model.torso + model.legs) / 2.0 - model.head;

    model.shoulder_torque = weight * d * model.angle.to_radians().cos().abs();

    let egui = &mut model.egui;

    let ctx = egui.begin_frame();

    egui::Window::new("Settings").show(&ctx, |ui| {
        ui.label(format!("Arms: {} meters", model.arms));
        ui.add(Slider::new(&mut model.arms, 0.1..=1.5));

        ui.label(format!("Torso: {} meters", model.torso));
        ui.add(Slider::new(&mut model.torso, 0.1..=1.0));

        ui.label(format!("Legs: {} meters", model.legs));
        ui.add(Slider::new(&mut model.legs, 0.1..=1.0));

        ui.label(format!("Head: {} meters", model.head));
        ui.add(Slider::new(&mut model.head, 0.1..=1.0));

        ui.label(format!("Angle: {} degrees", model.angle));
        ui.add(Slider::new(&mut model.angle, 0.0..=90.0));

        ui.label(format!("Weight: {} kilograms", model.weight));
        ui.add(Slider::new(&mut model.weight, 20.0..=200.0));

        ui.label(format!("X position: {}", model.offset.x));
        ui.add(Slider::new(&mut model.offset.x, -1000.0..=1000.0));

        ui.label(format!("torque: {}", model.shoulder_torque));
    });
}

fn view(app: &App, model: &Model, frame: Frame) {
    let draw = app.draw();

    let com =
        ((model.head + model.torso + model.legs) * 100.0 - model.head * 200.0) + model.offset.x;

    draw.background().color(rgb8(20, 20, 20));
    draw_arms(&draw, model)
        .color(rgb8(25, 199, 252))
        .caps_round();
    draw_part(&draw, model.head, -model.head, model)
        .color(rgb8(252, 203, 25))
        .caps_round();
    draw_part(&draw, model.legs, model.torso, model)
        .color(rgb8(191, 25, 252))
        .caps_round();
    draw_part(&draw, model.torso, 0.0, model).color(rgb8(252, 78, 45));
    draw.ellipse().radius(10.0).color(rgb8(30, 252, 108)).x(com);
    draw.arrow()
        .weight(5.0)
        .color(rgb8(30, 252, 108))
        .start(vec2(com, 0.0))
        .end(vec2(com, model.shoulder_torque / 4.0));
    draw.text(&format!("Torque: {:.2}N", model.shoulder_torque))
        .color(WHITE)
        .font_size(25)
        .x_y(com + 100.0, model.shoulder_torque / 8.0);

    draw.to_frame(app, &frame).unwrap();
    model.egui.draw_to_frame(&frame).unwrap();
}

fn ui_event(_app: &App, model: &mut Model, event: &WindowEvent) {
    model.egui.handle_raw_event(event);
}

fn draw_part<'a>(
    draw: &'a Draw,
    length: f32,
    start_x: f32,
    model: &'a Model,
) -> Drawing<'a, primitive::Line> {
    let unit: f32 = 200.0;
    let start: f32 = unit * start_x;
    draw.line()
        .start(vec2(start, 0.0) + model.offset)
        .end(vec2(start + unit * length, 0.0) + model.offset)
        .weight(8.0)
}

fn draw_arms<'a>(draw: &'a Draw, model: &'a Model) -> Drawing<'a, primitive::Line> {
    let unit: f32 = 200.0;
    draw.line()
        .start(vec2(0.0, 0.0))
        .xy(model.offset)
        .end(vec2(unit * model.arms, 0.0))
        .weight(8.0)
        .z_degrees(-model.angle)
}
