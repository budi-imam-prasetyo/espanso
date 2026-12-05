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

use espanso_engine::process::MatchSelector;
use log::{debug, warn};

pub trait MatchProvider {
    /// Returns the first id in `ids` that refers to a known match.
    fn first_existing(&self, ids: &[i32]) -> Option<i32>;
}

/// Headless match selector: Espanso ships without any GUI, so when several
/// matches share the same trigger the first one is expanded instead of
/// prompting the user with a search window.
pub struct MatchSelectorAdapter<'a> {
    match_provider: &'a dyn MatchProvider,
}

impl<'a> MatchSelectorAdapter<'a> {
    pub fn new(match_provider: &'a dyn MatchProvider) -> Self {
        Self { match_provider }
    }
}

impl MatchSelector for MatchSelectorAdapter<'_> {
    fn select(&self, matches_ids: &[i32], is_search: bool) -> Option<i32> {
        if is_search {
            warn!("the search bar is not available: Espanso is built without GUI support");
            return None;
        }

        let selected = self.match_provider.first_existing(matches_ids);

        if matches_ids.len() > 1 {
            debug!(
                "{} matches share the same trigger, expanding the first one ({selected:?})",
                matches_ids.len()
            );
        }

        selected
    }
}
