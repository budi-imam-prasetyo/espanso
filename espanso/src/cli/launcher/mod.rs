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

use crate::{
    exit_code::{
        LAUNCHER_ALREADY_RUNNING, LAUNCHER_CONFIG_DIR_POPULATION_FAILURE, LAUNCHER_SUCCESS,
    },
    lock::acquire_daemon_lock,
};
use log::error;

use super::{CliModule, CliModuleArgs};

mod daemon;

pub fn new() -> CliModule {
    #[allow(clippy::needless_update)]
    CliModule {
        requires_paths: true,
        enable_logs: false,
        subcommand: "launcher".to_string(),
        show_in_dock: true,
        entry: launcher_main,
        ..Default::default()
    }
}

fn launcher_main(args: CliModuleArgs) -> i32 {
    let paths = args.paths.expect("missing paths in launcher main");

    let lock_file = acquire_daemon_lock(&paths.runtime);
    if lock_file.is_none() {
        eprintln!("espanso is already running");
        return LAUNCHER_ALREADY_RUNNING;
    }
    drop(lock_file);

    let paths_overrides = args
        .paths_overrides
        .expect("missing paths overrides in launcher main");

    if let Err(err) = crate::config::populate_default_config(&paths.config) {
        error!("Error populating the config directory: {err:?}");
        return LAUNCHER_CONFIG_DIR_POPULATION_FAILURE;
    }

    daemon::launch_daemon(&paths_overrides).expect("failed to launch daemon");

    LAUNCHER_SUCCESS
}
