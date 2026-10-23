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
use log::{debug, info};
use std::path::{Path, PathBuf};

const ICON_BINARY: &[u8] = include_bytes!("res/icon.png");
const LOGO_NO_BACKGROUND_BINARY: &[u8] = include_bytes!("res/logo_no_background.png");

#[allow(dead_code)]
#[derive(Debug, Default)]
pub struct IconPaths {
    pub form_icon: Option<PathBuf>,
    pub search_icon: Option<PathBuf>,
    pub wizard_icon: Option<PathBuf>,

    pub tray_icon_normal: Option<PathBuf>,
    pub tray_icon_disabled: Option<PathBuf>,
    pub tray_icon_system_disabled: Option<PathBuf>,

    pub accessibility_image_1: Option<PathBuf>,
    pub accessibility_image_2: Option<PathBuf>,
    pub tray_explain_image: Option<PathBuf>,

    pub logo: Option<PathBuf>,
    pub logo_no_background: Option<PathBuf>,
}

pub fn load_icon_paths(runtime_dir: &Path) -> Result<IconPaths> {
    Ok(IconPaths {
        logo: Some(extract_icon(ICON_BINARY, &runtime_dir.join("iconv2.png"))?),
        search_icon: Some(extract_icon(ICON_BINARY, &runtime_dir.join("search.png"))?),
        logo_no_background: Some(extract_icon(
            LOGO_NO_BACKGROUND_BINARY,
            &runtime_dir.join("icon_no_background.png"),
        )?),
        ..Default::default()
    })
}

fn extract_icon(data: &[u8], target_file: &Path) -> Result<PathBuf> {
    if target_file.exists() {
        debug!(
            "skipping extraction for '{}', as it's already present",
            target_file.display()
        );
    } else {
        std::fs::write(target_file, data)?;
        info!("extracted icon to: {}", target_file.display());
    }

    Ok(target_file.to_owned())
}
