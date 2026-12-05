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

use log::error;

use crate::config::ConfigLoadResult;
use crate::path::Paths;

/// Outcome of loading the configuration. Errors are written to the log by
/// `crate::load_config`, as Espanso has no troubleshooting GUI.
pub enum LoadResult {
    Correct(ConfigLoadResult),
    Warning(ConfigLoadResult),
    Fatal,
}

pub fn load_config(paths: &Paths) -> LoadResult {
    match crate::load_config(&paths.config) {
        Ok(load_result) if load_result.non_fatal_errors.is_empty() => {
            LoadResult::Correct(load_result)
        }
        Ok(load_result) => LoadResult::Warning(load_result),
        Err(err) => {
            error!("unable to load the configuration: {err:?}");
            LoadResult::Fatal
        }
    }
}
