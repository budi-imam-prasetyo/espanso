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

use crate::path::Paths;
use espanso_engine::dispatch::TextUIHandler;
use log::info;

/// Headless text handler: without a GUI, text is written to the log instead
/// of being displayed in a window.
pub struct TextUIHandlerAdapter<'a> {
    paths: &'a Paths,
}

impl<'a> TextUIHandlerAdapter<'a> {
    pub fn new(paths: &'a Paths) -> Self {
        Self { paths }
    }
}

impl TextUIHandler for TextUIHandlerAdapter<'_> {
    fn show_text(&self, title: &str, text: &str) -> anyhow::Result<()> {
        info!("{title}:\n{text}");
        Ok(())
    }

    fn show_logs(&self) -> anyhow::Result<()> {
        info!(
            "logs are available at: {}",
            self.paths.runtime.join("espanso.log").display()
        );
        Ok(())
    }
}
