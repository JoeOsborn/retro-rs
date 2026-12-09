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

impl Input {
    #[must_use]
    pub fn state(&self, device: u32, index: u32, id: u32) -> i16 {
        let bitmask_enabled =
            (device == ffi::RETRO_DEVICE_JOYPAD) && (id == ffi::RETRO_DEVICE_ID_JOYPAD_MASK);
        if bitmask_enabled {
            let btns = self.joypad.unwrap_or_default();
            i16::from(btns)
        } else {
            match device {
                ffi::RETRO_DEVICE_JOYPAD => i16::from(self.joypad.is_some_and(|j| j.get(id))),
                ffi::RETRO_DEVICE_MOUSE => self.mouse.map_or(0, |m| m.get(id)),
                ffi::RETRO_DEVICE_KEYBOARD => self.keyboard.as_ref().map_or(0, |k| k.get(id)),
                ffi::RETRO_DEVICE_LIGHTGUN => self.lightgun.map_or(0, |l| l.get(id)),
                ffi::RETRO_DEVICE_ANALOG
                    if index == ffi::RETRO_DEVICE_INDEX_ANALOG_BUTTON =>
                {
                    i16::from(self.joypad.is_some_and(|j| j.get(id)))
                }
                ffi::RETRO_DEVICE_ANALOG => {
                    // definitely not "buttons", so just pass along to analog
                    self.analog.map_or(0, |a| a.get(index, id))
                }
                ffi::RETRO_DEVICE_POINTER => self.pointer.as_ref().map_or(0, |p| p.get(index, id)),
                //ffi::RETRO_DEVICE_NONE |
                _ => 0,
            }
        }
    }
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

impl Mouse {
    fn get(&self, id: u32) -> i16 {
        match id {
            0 => self.x,
            1 => self.y,
            2 => i16::from(self.left),
            3 => i16::from(self.right),
            4 => i16::from(self.wheel_up),
            5 => i16::from(self.wheel_down),
            6 => i16::from(self.middle),
            7 => i16::from(self.hwheel_up),
            8 => i16::from(self.hwheel_down),
            9 => i16::from(self.button_4),
            10 => i16::from(self.button_5),
            _ => 0,
        }
    }
}

pub use ffi::retro_key as Key;

#[derive(Default, Clone, Debug)]
pub struct Keyboard(pub Vec<Key>);

impl Keyboard {
    pub fn clear(&mut self) {
        self.0.clear();
    }
    fn get(&self, id: u32) -> i16 {
        i16::from(self.0.contains(&Key(id)))
    }
    fn modifiers(&self) -> u16 {
        let mut modf = 0;
        for k in &self.0 {
            match *k {
                Key::RETROK_NUMLOCK => modf |= ffi::retro_mod::RETROKMOD_NUMLOCK.0,
                Key::RETROK_CAPSLOCK => modf |= ffi::retro_mod::RETROKMOD_CAPSLOCK.0,
                Key::RETROK_SCROLLOCK => modf |= ffi::retro_mod::RETROKMOD_SCROLLOCK.0,
                Key::RETROK_RSHIFT | Key::RETROK_LSHIFT => {
                    modf |= ffi::retro_mod::RETROKMOD_SHIFT.0
                }
                Key::RETROK_RCTRL | Key::RETROK_LCTRL => {
                    modf |= ffi::retro_mod::RETROKMOD_CTRL.0
                }
                Key::RETROK_RALT | Key::RETROK_LALT => {
                    modf |= ffi::retro_mod::RETROKMOD_ALT.0
                }
                Key::RETROK_RMETA | Key::RETROK_LMETA => {
                    modf |= ffi::retro_mod::RETROKMOD_META.0
                }
                _ => (),
            }
        }
        modf.try_into().unwrap_or(0xFFFF)
    }
    fn code_to_char(code: Key) -> u32 {
        match code {
            Key(k) if k < 128 => k,
            Key::RETROK_KP0 => '0'.into(),
            Key::RETROK_KP1 => '1'.into(),
            Key::RETROK_KP2 => '2'.into(),
            Key::RETROK_KP3 => '3'.into(),
            Key::RETROK_KP4 => '4'.into(),
            Key::RETROK_KP5 => '5'.into(),
            Key::RETROK_KP6 => '6'.into(),
            Key::RETROK_KP7 => '7'.into(),
            Key::RETROK_KP8 => '8'.into(),
            Key::RETROK_KP9 => '9'.into(),
            Key::RETROK_KP_PERIOD => '.'.into(),
            Key::RETROK_KP_DIVIDE => '/'.into(),
            Key::RETROK_KP_MULTIPLY => '*'.into(),
            Key::RETROK_KP_MINUS => '-'.into(),
            Key::RETROK_KP_PLUS => '+'.into(),
            Key::RETROK_KP_ENTER => '\n'.into(),
            Key::RETROK_KP_EQUALS => '='.into(),
            _ => '\0'.into(),
        }
    }
    // Iterator over (down, keycode, chara, modifiers)
    pub fn apply(&self, newkb: &Self) -> impl Iterator<Item = (bool, Key, u32, u16)> {
        let new_mods = newkb.modifiers();
        let releases = self.0.iter().filter_map(move |oldk| {
            newkb
                .0
                .contains(oldk)
                .then_some((false, *oldk, Self::code_to_char(*oldk), new_mods))
        });
        let presses = newkb.0.iter().filter_map(move |newk| {
            (!self.0.contains(newk)).then_some((true, *newk, Self::code_to_char(*newk), new_mods))
        });
        releases.chain(presses)
    }
}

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
impl Lightgun {
    fn get(&self, id: u32) -> i16 {
        #[expect(clippy::used_underscore_binding)]
        match id {
            0 => self._x,
            1 => self._y,
            2 => i16::from(self.trigger),
            3 => i16::from(self.aux_a),
            4 => i16::from(self.aux_b),
            5 => i16::from(self._pause),
            6 => i16::from(self.start),
            7 => i16::from(self.select),
            8 => i16::from(self.aux_c),
            9 => i16::from(self.dpad_up),
            10 => i16::from(self.dpad_down),
            11 => i16::from(self.dpad_left),
            12 => i16::from(self.dpad_right),
            13 => self.screen_x,
            14 => self.screen_y,
            15 => i16::from(self.is_offscreen),
            16 => i16::from(self.reload),
            _ => 0,
        }
    }
}
#[derive(Default, Clone, Copy, Debug)]
pub struct Analog {
    pub left: (i16, i16),
    pub right: (i16, i16),
}

impl Analog {
    fn get(self, index: u32, id: u32) -> i16 {
        let (x, y) = match index {
            ffi::RETRO_DEVICE_INDEX_ANALOG_LEFT => self.left,
            ffi::RETRO_DEVICE_INDEX_ANALOG_RIGHT => self.right,
            _ => (0, 0),
        };
        match id {
            0 => x,
            1 => y,
            _ => 0,
        }
    }
}

#[derive(Default, Clone, Debug)]
pub struct Pointer(pub Vec<(i16, i16)>);
impl Pointer {
    fn get(&self, index: u32, id: u32) -> i16 {
        if id == ffi::RETRO_DEVICE_ID_POINTER_COUNT {
            return i16::try_from(self.0.len()).unwrap_or(0);
        }
        self.0.get(index as usize).map_or(0, |(x, y)| match id {
            ffi::RETRO_DEVICE_ID_POINTER_X => *x,
            ffi::RETRO_DEVICE_ID_POINTER_Y => *y,
            ffi::RETRO_DEVICE_ID_POINTER_PRESSED => 1,
            _ => 0,
        })
    }
}
