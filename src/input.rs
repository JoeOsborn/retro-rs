use gisst_rust_libretro_sys as ffi;
mod buttons;
pub use buttons::Buttons;

#[derive(Default, Clone, Debug)]
pub struct Input {
    pub joypad: Option<buttons::Buttons>,
    pub mouse: Option<Mouse>,
    pub keyboard: Option<Keyboard>,
    pub lightgun: Option<Lightgun>,
    pub analog: Option<Analog>,
    pub pointer: Option<Pointer>,
}

#[derive(Default, Clone, Copy, Debug)]
#[expect(clippy::struct_excessive_bools)]
pub struct Mouse {
    pub x: i16,
    pub y: i16,
    pub left: bool,
    pub right: bool,
    pub wheel_up: bool,
    pub wheel_down: bool,
    pub middle: bool,
    pub hwheel_up: bool,
    pub hwheel_down: bool,
    pub button_4: bool,
    pub button_5: bool,
}

#[derive(Default, Clone, Debug)]
pub struct Keyboard(pub Vec<ffi::retro_key>);

#[derive(Default, Clone, Copy, Debug)]
#[expect(clippy::struct_excessive_bools, clippy::pub_underscore_fields)]
pub struct Lightgun {
    pub _x: i16, // relative position, deprecated
    pub _y: i16, // relative position, deprecated
    pub trigger: bool,
    pub aux_a: bool,
    pub aux_b: bool,
    pub _pause: bool, // deprecated
    pub start: bool,
    pub select: bool,
    pub aux_c: bool,
    pub dpad_up: bool,
    pub dpad_down: bool,
    pub dpad_left: bool,
    pub dpad_right: bool,
    pub screen_x: i16,
    pub screen_y: i16,
    pub is_offscreen: bool,
    pub reload: bool,
}

#[derive(Default, Clone, Copy, Debug)]
pub struct Analog {
    pub left: (i16, i16),
    pub right: (i16, i16),
    pub buttons: buttons::Buttons,
}

#[derive(Default, Clone, Debug)]
pub struct Pointer(pub Vec<(i16, i16)>);
