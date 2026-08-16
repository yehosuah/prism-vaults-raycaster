use gilrs::{Axis, Button, Gilrs};

#[derive(Default, Clone, Copy)]
pub struct PadState {
    pub move_forward: f32,
    pub strafe: f32,
    pub turn: f32,
    pub confirm_pressed: bool,
    pub back_pressed: bool,
    pub up_pressed: bool,
    pub down_pressed: bool,
    pub connected: bool,
}

pub struct Controller {
    gilrs: Option<Gilrs>,
    previous_confirm: bool,
    previous_back: bool,
    previous_up: bool,
    previous_down: bool,
}

impl Controller {
    pub fn new() -> Self {
        Self {
            gilrs: Gilrs::new().ok(),
            previous_confirm: false,
            previous_back: false,
            previous_up: false,
            previous_down: false,
        }
    }

    pub fn poll(&mut self) -> PadState {
        let Some(gilrs) = self.gilrs.as_mut() else {
            return PadState::default();
        };
        while gilrs.next_event().is_some() {}
        let Some((_id, gamepad)) = gilrs.gamepads().find(|(_, gamepad)| gamepad.is_connected())
        else {
            return PadState::default();
        };

        let deadzone = |value: f32| if value.abs() < 0.16 { 0.0 } else { value };
        let confirm = gamepad.is_pressed(Button::South);
        let back = gamepad.is_pressed(Button::East) || gamepad.is_pressed(Button::Start);
        let up = gamepad.is_pressed(Button::DPadUp);
        let down = gamepad.is_pressed(Button::DPadDown);
        let state = PadState {
            move_forward: -deadzone(gamepad.value(Axis::LeftStickY)),
            strafe: deadzone(gamepad.value(Axis::LeftStickX)),
            turn: deadzone(gamepad.value(Axis::RightStickX)),
            confirm_pressed: confirm && !self.previous_confirm,
            back_pressed: back && !self.previous_back,
            up_pressed: up && !self.previous_up,
            down_pressed: down && !self.previous_down,
            connected: true,
        };
        self.previous_confirm = confirm;
        self.previous_back = back;
        self.previous_up = up;
        self.previous_down = down;
        state
    }
}
