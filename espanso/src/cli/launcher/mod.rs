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

use crate::preferences::Preferences;
use crate::{
    exit_code::{
        LAUNCHER_ALREADY_RUNNING, LAUNCHER_CONFIG_DIR_POPULATION_FAILURE, LAUNCHER_SUCCESS,
    },
    lock::acquire_daemon_lock,
};
use log::error;

use super::{CliModule, CliModuleArgs};

mod accessibility;
mod daemon;
mod util;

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

#[cfg(feature = "modulo")]
fn launcher_main(args: CliModuleArgs) -> i32 {
    use espanso_modulo::wizard::{MigrationResult, WizardHandlers, WizardOptions};
    let paths = args.paths.expect("missing paths in launcher main");

    // If espanso is already running, show a warning
    let lock_file = acquire_daemon_lock(&paths.runtime);
    if lock_file.is_none() {
        util::show_already_running_warning().expect("unable to show already running warning");
        return LAUNCHER_ALREADY_RUNNING;
    }
    drop(lock_file);

    let paths_overrides = args
        .paths_overrides
        .expect("missing paths overrides in launcher main");
    let icon_paths =
        crate::icon::load_icon_paths(&paths.runtime).expect("unable to load icon paths");

    let preferences =
        crate::preferences::get_default(&paths.runtime).expect("unable to initialize preferences");

    let is_welcome_page_enabled = !preferences.has_completed_wizard();

    let is_move_bundle_page_enabled = false;

    let is_legacy_version_page_enabled = false;
    let is_legacy_version_running_handler = Box::new(util::is_legacy_version_running);

    let is_wrong_edition_page_enabled = false;
    let wrong_edition_detected_os = espanso_modulo::wizard::DetectedOS::Unknown;

    let is_migrate_page_enabled = false;
    let backup_and_migrate_handler = Box::new(move || MigrationResult::Success);

    let is_auto_start_page_enabled = false;
    let is_add_path_page_enabled = false;
    let add_to_path_handler = Box::new(move || match util::add_espanso_to_path() {
        Ok(()) => true,
        Err(error) => {
            eprintln!("Add to path returned error: {error}");
            false
        }
    });

    let is_accessibility_page_enabled = false;
    let is_accessibility_enabled_handler = Box::new(accessibility::is_accessibility_enabled);
    let enable_accessibility_handler = Box::new(move || {
        accessibility::prompt_enable_accessibility();
    });

    let on_completed_handler = Box::new(move || {
        preferences.set_completed_wizard(true);
    });

    // Only show the wizard if a panel should be displayed
    let should_launch_daemon = if is_welcome_page_enabled
        || is_move_bundle_page_enabled
        || is_auto_start_page_enabled
        || is_add_path_page_enabled
        || is_accessibility_page_enabled
        || is_wrong_edition_page_enabled
    {
        espanso_modulo::wizard::show(WizardOptions {
            version: crate::VERSION.to_string(),
            is_welcome_page_enabled,
            is_move_bundle_page_enabled,
            is_legacy_version_page_enabled,
            is_wrong_edition_page_enabled,
            is_migrate_page_enabled,
            is_auto_start_page_enabled,
            is_add_path_page_enabled,
            is_accessibility_page_enabled,
            window_icon_path: icon_paths
                .wizard_icon
                .map(|path| path.to_string_lossy().to_string()),
            welcome_image_path: icon_paths
                .logo_no_background
                .map(|path| path.to_string_lossy().to_string()),
            accessibility_image_1_path: icon_paths
                .accessibility_image_1
                .map(|path| path.to_string_lossy().to_string()),
            accessibility_image_2_path: icon_paths
                .accessibility_image_2
                .map(|path| path.to_string_lossy().to_string()),
            detected_os: wrong_edition_detected_os,
            handlers: WizardHandlers {
                is_legacy_version_running: Some(is_legacy_version_running_handler),
                backup_and_migrate: Some(backup_and_migrate_handler),
                auto_start: None,
                add_to_path: Some(add_to_path_handler),
                enable_accessibility: Some(enable_accessibility_handler),
                is_accessibility_enabled: Some(is_accessibility_enabled_handler),
                on_completed: Some(on_completed_handler),
            },
        })
    } else {
        true
    };

    if let Err(err) = crate::config::populate_default_config(&paths.config) {
        error!("Error populating the config directory: {err:?}");

        // TODO: show an error message with GUI
        return LAUNCHER_CONFIG_DIR_POPULATION_FAILURE;
    }

    if should_launch_daemon {
        daemon::launch_daemon(&paths_overrides).expect("failed to launch daemon");
    }

    LAUNCHER_SUCCESS
}

#[cfg(not(feature = "modulo"))]
fn launcher_main(_: CliModuleArgs) -> i32 {
    // TODO: handle what happens here
    unimplemented!();
}
