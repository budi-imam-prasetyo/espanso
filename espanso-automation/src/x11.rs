//! A dedicated `XTest` connection. It never releases keys it did not press.
use crate::{Action, Backend, Key, Plan};
use anyhow::{anyhow, ensure, Result};
use std::{
    collections::{BTreeMap, BTreeSet},
    ffi::{c_char, c_int, c_long, c_uint, c_ulong, c_void},
    ptr::NonNull,
};

#[repr(C)]
#[derive(Default)]
struct State {
    group: u8,
    locked_group: u8,
    base_group: u16,
    latched_group: u16,
    mods: u8,
    base_mods: u8,
    latched_mods: u8,
    locked_mods: u8,
    compat_state: u8,
    grab_mods: u8,
    compat_grab_mods: u8,
    lookup_mods: u8,
    compat_lookup_mods: u8,
    ptr_buttons: u16,
}

// Common prefix of XkbAnyEvent, including the subtype shared by XKB events.
#[repr(C)]
struct XkbEvent {
    kind: c_int,
    serial: c_ulong,
    send_event: c_int,
    display: *mut c_void,
    time: c_ulong,
    subtype: c_int,
}
#[link(name = "X11")]
extern "C" {
    fn XOpenDisplay(name: *const c_char) -> *mut c_void;
    fn XCloseDisplay(display: *mut c_void) -> c_int;
    fn XFlush(display: *mut c_void) -> c_int;
    fn XGetInputFocus(display: *mut c_void, window: *mut c_ulong, revert: *mut c_int) -> c_int;
    fn XQueryKeymap(display: *mut c_void, keys: *mut u8) -> c_int;
    fn XKeysymToKeycode(display: *mut c_void, symbol: c_ulong) -> u8;
    fn XkbKeycodeToKeysym(display: *mut c_void, code: u8, group: c_int, level: c_int) -> c_ulong;
    fn XkbGetState(display: *mut c_void, device: c_uint, state: *mut State) -> c_int;
    fn XkbQueryExtension(
        display: *mut c_void,
        opcode: *mut c_int,
        event: *mut c_int,
        error: *mut c_int,
        major: *mut c_int,
        minor: *mut c_int,
    ) -> c_int;
    fn XkbSelectEvents(
        display: *mut c_void,
        device: c_uint,
        affect: c_uint,
        values: c_uint,
    ) -> c_int;
    fn XPending(display: *mut c_void) -> c_int;
    fn XNextEvent(display: *mut c_void, event: *mut c_void) -> c_int;
}
#[link(name = "Xtst")]
extern "C" {
    fn XTestQueryExtension(
        display: *mut c_void,
        event: *mut c_int,
        error: *mut c_int,
        major: *mut c_int,
        minor: *mut c_int,
    ) -> c_int;
    fn XTestFakeKeyEvent(
        display: *mut c_void,
        code: c_uint,
        pressed: c_int,
        delay: c_ulong,
    ) -> c_int;
}

pub struct X11 {
    display: NonNull<c_void>,
    focus: c_ulong,
    group: u8,
    locks: u8,
    event_base: c_int,
    mappings: BTreeMap<u32, (u8, bool)>,
    owned: BTreeSet<u8>,
    active: BTreeMap<u32, Vec<u8>>,
}
impl X11 {
    pub fn open() -> Result<Self> {
        // The connection is created and used only on the automation worker thread.
        let display = NonNull::new(unsafe { XOpenDisplay(std::ptr::null()) })
            .ok_or_else(|| anyhow!("cannot connect to X11 display"))?;
        let mut result = Self {
            display,
            focus: 0,
            group: 0,
            locks: 0,
            event_base: 0,
            mappings: BTreeMap::new(),
            owned: BTreeSet::new(),
            active: BTreeMap::new(),
        };
        let (mut opcode, mut error, mut major, mut minor, mut event) = (0, 0, 1, 0, 0);
        ensure!(
            unsafe {
                XkbQueryExtension(
                    result.ptr(),
                    &mut opcode,
                    &mut event,
                    &mut error,
                    &mut major,
                    &mut minor,
                )
            } != 0,
            "XKB is unavailable"
        );
        result.event_base = event;
        ensure!(
            unsafe { XkbSelectEvents(result.ptr(), 0x0100, 3, 3) } != 0,
            "cannot subscribe to XKB keymap changes"
        );
        ensure!(
            unsafe {
                XTestQueryExtension(result.ptr(), &mut event, &mut error, &mut major, &mut minor)
            } != 0,
            "XTest is unavailable"
        );
        Ok(result)
    }
    fn ptr(&self) -> *mut c_void {
        self.display.as_ptr()
    }
    fn state(&self) -> Result<State> {
        let mut state = State::default();
        ensure!(
            unsafe { XkbGetState(self.ptr(), 0x0100, &mut state) } == 0,
            "cannot obtain XKB state"
        );
        Ok(state)
    }
    fn focused(&self) -> c_ulong {
        let (mut window, mut revert) = (0, 0);
        unsafe { XGetInputFocus(self.ptr(), &mut window, &mut revert) };
        window
    }
    fn mapping(&self, symbol: u32) -> Result<(u8, bool)> {
        let code = unsafe { XKeysymToKeycode(self.ptr(), c_ulong::from(symbol)) };
        ensure!(code!=0,"text/key is unavailable in the current X11 keymap; no global keymap remapping was attempted");
        for level in 0..=1 {
            if unsafe { XkbKeycodeToKeysym(self.ptr(), code, c_int::from(self.group), level) }
                == c_ulong::from(symbol)
            {
                return Ok((code, level == 1));
            }
        }
        Err(anyhow!(
            "key requires an unsupported XKB level; use a supported layout"
        ))
    }
    fn send(&mut self, code: u8, pressed: bool) -> Result<()> {
        if pressed {
            ensure!(
                self.owned.insert(code),
                "key is already owned by automation"
            );
        }
        let success =
            unsafe { XTestFakeKeyEvent(self.ptr(), c_uint::from(code), c_int::from(pressed), 0) }
                != 0;
        unsafe { XFlush(self.ptr()) };
        ensure!(success, "XTest rejected an input event");
        if !pressed {
            self.owned.remove(&code);
        }
        Ok(())
    }
}
impl Backend for X11 {
    fn prepare(&mut self, plan: &Plan) -> Result<()> {
        self.focus = self.focused();
        ensure!(self.focus > 1, "no focused X11 target window");
        let state = self.state()?;
        self.group = state.group;
        self.locks = state.locked_mods;
        ensure!(
            state.latched_mods == 0 && state.locked_mods & 2 == 0,
            "release latched modifiers and disable CapsLock before automation"
        );
        let mut symbols = BTreeSet::new();
        symbols.insert(Key::shift().keysym());
        for action in plan.steps() {
            match action {
                Action::Text { value } => symbols.extend(value.chars().map(Key::text_symbol)),
                Action::Key { key } | Action::KeyDown { key } | Action::KeyUp { key } => {
                    symbols.insert(key.keysym());
                }
                Action::Shortcut { keys } => symbols.extend(keys.iter().map(|k| k.keysym())),
                _ => {}
            }
        }
        for symbol in symbols {
            self.mappings.insert(symbol, self.mapping(symbol)?);
        }
        self.check_context()
    }
    fn check_context(&mut self) -> Result<()> {
        // Only mapping events on our private connection; no global key-event subscription.
        while unsafe { XPending(self.ptr()) } > 0 {
            let mut event = [c_long::from(0); 24];
            unsafe { XNextEvent(self.ptr(), event.as_mut_ptr().cast()) };
            let kind = unsafe { event.as_ptr().cast::<c_int>().read() };
            // Xlib may also select internal XKB state notifications. All XKB
            // subtypes share one event code; our own Shift/Ctrl transitions
            // must not be mistaken for a new keyboard or changed keymap.
            let mapping_changed = kind == self.event_base
                && matches!(
                    unsafe { (*event.as_ptr().cast::<XkbEvent>()).subtype },
                    0 | 1
                );
            ensure!(
                kind != 34 && !mapping_changed,
                "X11 keyboard/keymap changed; automation cancelled"
            );
        }
        ensure!(
            self.focused() == self.focus,
            "focused X11 window changed or closed; automation cancelled"
        );
        let state = self.state()?;
        ensure!(
            state.group == self.group && state.locked_mods == self.locks && state.latched_mods == 0,
            "keyboard layout/modifier state changed; automation cancelled"
        );
        let mut actual = [0_u8; 32];
        unsafe { XQueryKeymap(self.ptr(), actual.as_mut_ptr()) };
        let mut expected = [0_u8; 32];
        for code in &self.owned {
            expected[usize::from(*code) / 8] |= 1 << (*code % 8);
        }
        ensure!(
            actual == expected,
            "physical key state changed; release keys before retrying automation"
        );
        Ok(())
    }
    fn press(&mut self, symbol: u32) -> Result<()> {
        let (code, shift) = *self
            .mappings
            .get(&symbol)
            .ok_or_else(|| anyhow!("key was not preflighted"))?;
        ensure!(!self.active.contains_key(&symbol), "key is already active");
        let mut codes = vec![];
        if shift {
            let shift_code = self.mappings[&Key::shift().keysym()].0;
            ensure!(
                !self.owned.contains(&shift_code),
                "shift would overlap another held key"
            );
            codes.push(shift_code);
        }
        codes.push(code);
        self.active.insert(symbol, codes.clone());
        for code in codes {
            self.send(code, true)?;
        }
        Ok(())
    }
    fn release(&mut self, symbol: u32) -> Result<()> {
        if let Some(codes) = self.active.remove(&symbol) {
            for code in codes.into_iter().rev() {
                if self.owned.contains(&code) {
                    self.send(code, false)?;
                }
            }
        }
        Ok(())
    }
}
impl Drop for X11 {
    fn drop(&mut self) {
        for code in self.owned.iter().copied() {
            unsafe { XTestFakeKeyEvent(self.ptr(), c_uint::from(code), 0, 0) };
        }
        unsafe {
            XFlush(self.ptr());
            XCloseDisplay(self.ptr());
        }
    }
}
