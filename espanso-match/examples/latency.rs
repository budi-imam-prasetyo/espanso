//! Rolling recognition only: no event capture, rendering, IPC or input injection.
use espanso_match::{
    event::{Event, Key},
    rolling::{
        matcher::{RollingMatcher, RollingMatcherOptions, RollingMatcherState},
        RollingMatch, StringMatchOptions,
    },
    Matcher,
};
use std::{hint::black_box, time::Instant};

fn main() {
    let matches: Vec<_> = (0..1000)
        .map(|id| {
            RollingMatch::from_string(
                id,
                &format!(":bench{id:04}"),
                &StringMatchOptions::default(),
            )
        })
        .collect();
    let matcher = RollingMatcher::new(&matches, RollingMatcherOptions::default());
    let events: Vec<_> = ":bench0999"
        .chars()
        .map(|c| Event::Key {
            key: Key::Other,
            chars: Some(c.to_string()),
        })
        .collect();
    let mut samples = Vec::with_capacity(10_000);
    for iteration in 0..10_100 {
        let mut state = RollingMatcherState::default();
        let mut found = 0;
        let start = Instant::now();
        for event in &events {
            let (next, result) = matcher.process(Some(&state), black_box(event.clone()));
            state = next;
            found += result.len();
            black_box(&state);
        }
        let elapsed = start.elapsed().as_nanos();
        assert_eq!(found, 1);
        if iteration >= 100 {
            samples.push(elapsed);
        }
    }
    println!(
        "{{\"matches\":1000,\"events_per_sample\":{},\"warmup\":100,\"samples_ns\":{samples:?}}}",
        events.len()
    );
}
