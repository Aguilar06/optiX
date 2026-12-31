//! Native Linux gamepad navigation via gilrs.

use gilrs::{Axis, Button, EventType, Gilrs};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PadAction {
    Up,
    Down,
    Left,
    Right,
    Confirm, // A / Cross
    Back,    // B / Circle
    Favorite,// Y / Triangle
    Details, // X / Square
    PrevTab, // LB / L1
    NextTab, // RB / R1
}

pub struct GamepadInput {
    gilrs: Option<Gilrs>,
    last_stick_move: Instant,
    pub connected_name: Option<String>,
}

impl GamepadInput {
    pub fn new() -> Self {
        let gilrs = Gilrs::new().ok();
        let connected_name = gilrs.as_ref().and_then(|g| {
            g.gamepads()
                .next()
                .map(|(_, pad)| pad.name().to_string())
        });
        Self {
            gilrs,
            last_stick_move: Instant::now() - Duration::from_secs(1),
            connected_name,
        }
    }

    pub fn poll(&mut self) -> Vec<PadAction> {
        let Some(gilrs) = &mut self.gilrs else {
            return Vec::new();
        };

        let mut actions = Vec::new();
        while let Some(ev) = gilrs.next_event() {
            match ev.event {
                EventType::Connected => {
                    self.connected_name = Some(gilrs.gamepad(ev.id).name().to_string());
                }
                EventType::Disconnected => {
                    self.connected_name = gilrs
                        .gamepads()
                        .next()
                        .map(|(_, pad)| pad.name().to_string());
                }
                EventType::ButtonPressed(btn, _) => match btn {
                    Button::DPadUp => actions.push(PadAction::Up),
                    Button::DPadDown => actions.push(PadAction::Down),
                    Button::DPadLeft => actions.push(PadAction::Left),
                    Button::DPadRight => actions.push(PadAction::Right),
                    Button::South => actions.push(PadAction::Confirm),
                    Button::East => actions.push(PadAction::Back),
                    Button::North => actions.push(PadAction::Favorite),
                    Button::West => actions.push(PadAction::Details),
                    Button::LeftTrigger => actions.push(PadAction::PrevTab),
                    Button::RightTrigger => actions.push(PadAction::NextTab),
                    _ => {}
                },
                EventType::AxisChanged(axis, val, _) => {
                    if val.abs() > 0.65 && self.last_stick_move.elapsed() > Duration::from_millis(210)
                    {
                        match axis {
                            Axis::LeftStickY => {
                                actions.push(if val > 0.0 {
                                    PadAction::Up
                                } else {
                                    PadAction::Down
                                });
                                self.last_stick_move = Instant::now();
                            }
                            Axis::LeftStickX => {
                                actions.push(if val > 0.0 {
                                    PadAction::Right
                                } else {
                                    PadAction::Left
                                });
                                self.last_stick_move = Instant::now();
                            }
                            _ => {}
                        }
                    }
                }
                _ => {}
            }
        }
        actions
    }
}
