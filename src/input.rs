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
    // input events: port, device, idx, id, val
    // keyboard events: down, keycode, chara, modifiers
    pub fn apply_all(
        inputs: &mut Vec<Input>,
        inps: impl IntoIterator<Item = (u32, u32, u32, u32, i16)>,
        keybs: impl IntoIterator<Item = (bool, Key, u32, u16)>,
    ) {
        let mut kb = inputs
            .iter_mut()
            .filter_map(|inp| inp.keyboard.take())
            .next()
            .unwrap_or(Keyboard::default());
        inputs.clear();
        // for each inp event, ...
        for (port, device, idx, id, val) in inps {
            let port = port as usize;
            if inputs.len() <= port {
                inputs.resize(port + 1, Input::default());
            }
            let input = &mut inputs[port];
            match device {
                ffi::RETRO_DEVICE_JOYPAD => {
                    let btn = input.joypad.get_or_insert_default();
                    *btn = btn.apply(id, val);
                }
                ffi::RETRO_DEVICE_ANALOG if idx == ffi::RETRO_DEVICE_INDEX_ANALOG_BUTTON => {
                    let btn = input.joypad.get_or_insert_default();
                    *btn = btn.apply(id, val);
                }
                ffi::RETRO_DEVICE_MOUSE => {
                    input.mouse.get_or_insert_default().apply(id, val);
                }
                ffi::RETRO_DEVICE_KEYBOARD => {
                    let key = Key(id);
                    kb.apply_events(std::iter::once((
                        (val != 0),
                        key,
                        Keyboard::code_to_char(key),
                        kb.modifiers(),
                    )));
                }
                ffi::RETRO_DEVICE_LIGHTGUN => {
                    input.lightgun.get_or_insert_default().apply(id, val);
                }
                ffi::RETRO_DEVICE_ANALOG => {
                    // definitely not "buttons", so just pass along to analog
                    input.analog.get_or_insert_default().apply(idx, id, val);
                }
                ffi::RETRO_DEVICE_POINTER => {
                    input.pointer.get_or_insert_default().apply(idx, id, val);
                }
                ffi::RETRO_DEVICE_NONE => {}
                _ => {
                    eprintln!("Unrecognized device ID {device}")
                }
            }
        }
        kb.apply_events(keybs);
        if !kb.is_empty() {
            if inputs.is_empty() {
                inputs.push(Input::default());
            }
            inputs[0].keyboard = Some(kb);
        }
    }
    #[must_use]
    pub fn state(&self, device: u32, index: u32, id: u32) -> i16 {
        let bitmask_enabled = (device == ffi::RETRO_DEVICE_JOYPAD
            || device == ffi::RETRO_DEVICE_ANALOG)
            && (id == ffi::RETRO_DEVICE_ID_JOYPAD_MASK);
        if bitmask_enabled {
            let btns = self.joypad.unwrap_or_default();
            i16::from(btns)
        } else {
            match device {
                ffi::RETRO_DEVICE_JOYPAD => i16::from(self.joypad.is_some_and(|j| j.get(id))),
                ffi::RETRO_DEVICE_MOUSE => self.mouse.map_or(0, |m| m.get(id)),
                ffi::RETRO_DEVICE_KEYBOARD => self.keyboard.as_ref().map_or(0, |k| k.get(id)),
                ffi::RETRO_DEVICE_LIGHTGUN => self.lightgun.map_or(0, |l| l.get(id)),
                ffi::RETRO_DEVICE_ANALOG if index == ffi::RETRO_DEVICE_INDEX_ANALOG_BUTTON => {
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
    // TODO: should these and the ones in get use constants?
    fn apply(&mut self, id: u32, val: i16) {
        match id {
            0 => self.x = val,
            1 => self.y = val,
            2 => self.left = val != 0,
            3 => self.right = val != 0,
            4 => self.wheel_up = val != 0,
            5 => self.wheel_down = val != 0,
            6 => self.middle = val != 0,
            7 => self.hwheel_up = val != 0,
            8 => self.hwheel_down = val != 0,
            9 => self.button_4 = val != 0,
            10 => self.button_5 = val != 0,
            _ => (),
        }
    }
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
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    pub fn apply_events(&mut self, evts: impl IntoIterator<Item = (bool, Key, u32, u16)>) {
        for (down, key, chr, modf) in evts {
            let (key, keymods) = if key == Key::RETROK_UNKNOWN {
                Self::char_to_code(chr)
            } else {
                (key, 0)
            };
            self.update_modifiers(keymods | modf);
            if down {
                if !self.0.contains(&key) {
                    self.0.push(key);
                }
            } else if let Some(idx) = self.0.iter().position(|k| *k == key) {
                self.0.remove(idx);
            }
        }
    }
    fn update_modifiers(&mut self, mods: u16) {
        // self mod, other mod
        let mods = u32::from(mods);
        for (modflag, left, right) in &[
            (
                ffi::retro_mod::RETROKMOD_SHIFT,
                Key::RETROK_LSHIFT,
                Key::RETROK_RSHIFT,
            ),
            (
                ffi::retro_mod::RETROKMOD_CTRL,
                Key::RETROK_LCTRL,
                Key::RETROK_RCTRL,
            ),
            (
                ffi::retro_mod::RETROKMOD_ALT,
                Key::RETROK_LALT,
                Key::RETROK_RALT,
            ),
            (
                ffi::retro_mod::RETROKMOD_META,
                Key::RETROK_LMETA,
                Key::RETROK_RMETA,
            ),
            (
                ffi::retro_mod::RETROKMOD_NUMLOCK,
                Key::RETROK_NUMLOCK,
                Key::RETROK_NUMLOCK,
            ),
            (
                ffi::retro_mod::RETROKMOD_SCROLLOCK,
                Key::RETROK_SCROLLOCK,
                Key::RETROK_SCROLLOCK,
            ),
            (
                ffi::retro_mod::RETROKMOD_CAPSLOCK,
                Key::RETROK_CAPSLOCK,
                Key::RETROK_CAPSLOCK,
            ),
        ] {
            let diff: i8 = (if mods & modflag.0 != 0 { 1 } else { 0 })
                - if (u32::from(self.modifiers()) & modflag.0) != 0 {
                    1
                } else {
                    0
                };
            if diff > 0 {
                // added, use left
                self.0.push(*left);
            } else {
                // removed, delete left and right if present
                if let Some(lidx) = self.0.iter().position(|k| k == left) {
                    self.0.swap_remove(lidx);
                }
                if let Some(ridx) = self.0.iter().position(|k| k == right) {
                    self.0.swap_remove(ridx);
                }
            }
        }
    }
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
                Key::RETROK_RCTRL | Key::RETROK_LCTRL => modf |= ffi::retro_mod::RETROKMOD_CTRL.0,
                Key::RETROK_RALT | Key::RETROK_LALT => modf |= ffi::retro_mod::RETROKMOD_ALT.0,
                Key::RETROK_RMETA | Key::RETROK_LMETA => modf |= ffi::retro_mod::RETROKMOD_META.0,
                _ => (),
            }
        }
        modf.try_into().unwrap_or(0xFFFF)
    }
    fn char_to_code(chara: u32) -> (Key, u16) {
        if (65..91).contains(&chara) {
            (
                Key(chara + 32),
                u16::try_from(ffi::retro_mod::RETROKMOD_SHIFT.0).unwrap_or(0),
            )
        } else {
            (Key(chara), 0)
        }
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
    pub fn update(&mut self, newkb: &Self, changes: &mut Vec<(bool, Key, u32, u16)>) {
        let new_mods = newkb.modifiers();
        changes.clear();
        let v = &self.0;
        changes.extend(v.iter().filter_map(move |oldk| {
            (!newkb.0.contains(oldk)).then_some((false, *oldk, Self::code_to_char(*oldk), new_mods))
        }));
        changes.extend(newkb.0.iter().filter_map(move |newk| {
            (!v.contains(newk)).then_some((true, *newk, Self::code_to_char(*newk), new_mods))
        }));
        self.0.clear();
        self.0.extend_from_slice(&newkb.0);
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
    // TODO: should these and the ones in get use constants?
    fn apply(&mut self, id: u32, val: i16) {
        match id {
            0 => self._x = val,
            1 => self._y = val,
            2 => self.trigger = val != 0,
            3 => self.aux_a = val != 0,
            4 => self.aux_b = val != 0,
            5 => self._pause = val != 0,
            6 => self.start = val != 0,
            7 => self.select = val != 0,
            8 => self.aux_c = val != 0,
            9 => self.dpad_up = val != 0,
            10 => self.dpad_down = val != 0,
            11 => self.dpad_left = val != 0,
            12 => self.dpad_right = val != 0,
            13 => self.screen_x = val,
            14 => self.screen_y = val,
            15 => self.is_offscreen = val != 0,
            16 => self.reload = val != 0,
            _ => {}
        }
    }
    fn get(&self, id: u32) -> i16 {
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
    // TODO: should the id checks here and in get use constants?
    fn apply(&mut self, idx: u32, id: u32, val: i16) {
        let (x, y) = match idx {
            ffi::RETRO_DEVICE_INDEX_ANALOG_LEFT => &mut self.left,
            ffi::RETRO_DEVICE_INDEX_ANALOG_RIGHT => &mut self.right,
            _ => {
                return;
            }
        };
        match id {
            0 => *x = val,
            1 => *y = val,
            _ => {}
        }
    }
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
    fn apply(&mut self, index: u32, id: u32, val: i16) {
        let index = usize::try_from(index).unwrap_or(0);
        if id == ffi::RETRO_DEVICE_ID_POINTER_COUNT {
            self.0.resize(usize::try_from(val).unwrap_or(0), (0, 0));
            return;
        } else if id == ffi::RETRO_DEVICE_ID_POINTER_PRESSED && val == 0 {
            self.0.truncate(index);
            return;
        }
        if self.0.len() <= index {
            self.0.resize(index + 1, (0, 0));
        }
        let touch = &mut self.0[index];
        match id {
            ffi::RETRO_DEVICE_ID_POINTER_X => touch.0 = val,
            ffi::RETRO_DEVICE_ID_POINTER_Y => touch.1 = val,
            _ => {}
        }
    }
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
