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

use super::super::Middleware;
use crate::event::{Event, EventType};
use log::error;
use std::path::Path;
use std::process::Command;

pub trait ConfigPathProvider {
    fn get_config_path(&self) -> &Path;
}

pub struct ConfigMiddleware<'a> {
    provider: &'a dyn ConfigPathProvider,
    opener: &'a str,
}

impl<'a> ConfigMiddleware<'a> {
    pub fn new(provider: &'a dyn ConfigPathProvider) -> Self {
        Self {
            provider,
            opener: "xdg-open",
        }
    }
}

impl Middleware for ConfigMiddleware<'_> {
    fn name(&self) -> &'static str {
        "open_config"
    }

    fn next(&self, event: Event, _dispatch: &mut dyn FnMut(Event)) -> Event {
        if !matches!(event.etype, EventType::ShowConfigFolder) {
            return event;
        }

        let config_path = match self.provider.get_config_path().canonicalize() {
            Ok(path) => path,
            Err(err) => {
                error!("unable to canonicalize the config path: {err}");
                self.provider.get_config_path().to_owned()
            }
        };
        match Command::new(self.opener).arg(config_path).status() {
            Ok(status) if !status.success() => {
                error!("xdg-open returned a non-zero exit status: {status}");
            }
            Err(err) => error!("unable to execute xdg-open: {err}"),
            _ => {}
        }
        Event::caused_by(event.source_id, EventType::NOOP)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct UnusedProvider;
    impl ConfigPathProvider for UnusedProvider {
        fn get_config_path(&self) -> &Path {
            panic!("unrelated events must not access the filesystem");
        }
    }

    struct MissingPathProvider;
    impl ConfigPathProvider for MissingPathProvider {
        fn get_config_path(&self) -> &Path {
            Path::new("/nonexistent-espanso-audit/config")
        }
    }

    #[test]
    fn unrelated_event_preserves_type_and_source_without_reading_config_path() {
        let middleware = ConfigMiddleware::new(&UnusedProvider);
        let result = middleware.next(Event::caused_by(42, EventType::Heartbeat), &mut |_| {
            panic!("unrelated events must not dispatch events");
        });
        assert_eq!(result.source_id, 42);
        assert!(matches!(result.etype, EventType::Heartbeat));
    }

    #[test]
    fn missing_opener_and_missing_config_directory_do_not_crash_engine() {
        let middleware = ConfigMiddleware {
            provider: &MissingPathProvider,
            opener: "/nonexistent-espanso-audit/xdg-open",
        };
        let result = middleware.next(
            Event::caused_by(42, EventType::ShowConfigFolder),
            &mut |_| {},
        );
        assert_eq!(result.source_id, 42);
        assert!(matches!(result.etype, EventType::NOOP));
    }

    #[test]
    fn failing_opener_does_not_crash_engine() {
        let middleware = ConfigMiddleware {
            provider: &MissingPathProvider,
            opener: "/bin/false",
        };
        let result = middleware.next(
            Event::caused_by(42, EventType::ShowConfigFolder),
            &mut |_| {},
        );
        assert!(matches!(result.etype, EventType::NOOP));
    }
}
