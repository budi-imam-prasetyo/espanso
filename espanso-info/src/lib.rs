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

#[cfg(not(feature = "wayland"))]
mod x11;

#[cfg(feature = "wayland")]
mod wayland;

pub trait AppInfoProvider {
    fn get_info(&self) -> AppInfo;
}

#[derive(Debug, Clone)]
pub struct AppInfo {
    pub title: Option<String>,
    pub exec: Option<String>,
    pub class: Option<String>,
}

#[cfg(not(feature = "wayland"))]
pub fn get_provider() -> Result<Box<dyn AppInfoProvider>> {
    info!("using X11AppInfoProvider");
    Ok(Box::new(x11::X11AppInfoProvider::new()))
}

#[cfg(feature = "wayland")]
#[allow(clippy::match_str_case_mismatch)]
pub fn get_provider() -> Result<Box<dyn AppInfoProvider>> {
    use std::env;
    use std::process::Command;

    let session_desktop = env::var("XDG_SESSION_DESKTOP")
        .unwrap_or_default()
        .to_lowercase();
    let current_desktop = env::var("XDG_CURRENT_DESKTOP")
        .unwrap_or_default()
        .to_lowercase();

    for value in [&session_desktop, &current_desktop] {
        match value.as_str() {
            "niri" => {
                info!("using WaylandNiriAppInfoProvider");
                return Ok(Box::new(wayland::WaylandNiriAppInfoProvider::new()));
            }
            "kde" => {
                if Command::new("kdotool")
                    .arg("getactivewindow")
                    .arg("getwindowclassname")
                    .output()
                    .is_ok()
                {
                    info!("using WaylandKDEAppInfoProvider");
                    return Ok(Box::new(wayland::WaylandKDEAppInfoProvider::new()));
                }
                info!("kdotool missing or not available for the current wayland DE.");
            }
            "sway" | "hyprland" | "labwc" | "wayfire" | "budgie" => {
                if Command::new("wlrctl")
                    .arg("toplevel")
                    .arg("list")
                    .output()
                    .is_ok()
                {
                    info!("using WaylandWlrootsAppInfoProvider");
                    return Ok(Box::new(wayland::WaylandWlrootsAppInfoProvider::new()));
                }
                info!("wlrctl missing or not available for the current wayland DE.");
            }
            _ => {}
        }
    }

    // Fallback: try wlrctl for unknown wlroots-based compositors
    if Command::new("wlrctl")
        .arg("toplevel")
        .arg("list")
        .output()
        .is_ok()
    {
        info!("using WaylandWlrootsAppInfoProvider (detected via wlrctl availability)");
        return Ok(Box::new(wayland::WaylandWlrootsAppInfoProvider::new()));
    }

    info!("no appropriate WaylandAppInfoProvider found for current DE/WM");
    Ok(Box::new(wayland::WaylandEmptyAppInfoProvider::new()))
}
