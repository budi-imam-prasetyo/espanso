/*
 * This file is part of espanso.
 *
 * Copyright (C) 2019-2021 Federico Terzi
 *
 * espanso is free software: you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation, either version 3 of the License, or
 * (at your option) any later version.
 *
 * espanso is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with espanso.  If not, see <https://www.gnu.org/licenses/>.
 */

use anyhow::Result;
use log::info;

pub mod keys;

mod evdev;

mod linux;

pub trait Injector {
    fn send_string(&self, string: &str, options: InjectionOptions) -> Result<()>;
    fn send_keys(&self, keys: &[keys::Key], options: InjectionOptions) -> Result<()>;
    fn send_key_combination(&self, keys: &[keys::Key], options: InjectionOptions) -> Result<()>;
}

#[allow(dead_code)]
#[derive(Clone, Copy)]
pub struct InjectionOptions {
    // Delay between injected events
    pub delay: i32,

    // Used to set a modifier-specific delay.
    // NOTE: Only relevant on Wayland systems.
    pub evdev_modifier_delay: u32,
}

impl Default for InjectionOptions {
    fn default() -> Self {
        Self {
            delay: 1,
            evdev_modifier_delay: 10,
        }
    }
}

#[allow(dead_code)]
#[derive(Default)]
pub struct InjectorCreationOptions {
    // Overwrite the list of modifiers to be scanned when
    // populating the evdev injector lookup maps
    pub evdev_modifiers: Option<Vec<u32>>,

    // Overwrite the maximum number of modifiers used tested in
    // a single combination to populate the lookup maps
    pub evdev_max_modifier_combination_len: Option<i32>,

    // Can be used to overwrite the keymap configuration
    // used by espanso to inject key presses.
    pub evdev_keyboard_rmlvo: Option<KeyboardConfig>,

    // An optional provider that can be used by the injector
    // to determine which keys are pressed at the time of injection.
    // This is needed on Wayland to "wait" for key releases when
    // the injected string contains a key that it's currently pressed.
    // Otherwise, a key that is already pressed cannot be injected.
    pub keyboard_state_provider: Option<Box<dyn KeyboardStateProvider>>,
}

// This struct identifies the keyboard layout that
// should be used by EVDEV when loading the keymap.
// For more information: https://xkbcommon.org/doc/current/structxkb__rule__names.html
pub struct KeyboardConfig {
    pub rules: Option<String>,
    pub model: Option<String>,
    pub layout: Option<String>,
    pub variant: Option<String>,
    pub options: Option<String>,
}

pub trait KeyboardStateProvider {
    fn is_key_pressed(&self, code: u32) -> bool;
}

pub fn get_injector(options: InjectorCreationOptions) -> Result<Box<dyn Injector>> {
    info!("using EVDEVInjector");
    Ok(Box::new(evdev::EVDEVInjector::new(options)?))
}
