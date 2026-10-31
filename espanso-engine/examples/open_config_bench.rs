//! Isolated middleware benchmark; this is not end-to-end keyboard latency.
use std::{cell::Cell, hint::black_box, path::Path, time::Instant};

pub use espanso_engine::event;
mod process {
    pub use espanso_engine::process::Middleware;
    pub mod middleware {
        pub mod open_config {
            include!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/src/process/middleware/open_config.rs"
            ));
        }
    }
}

use event::{Event, EventType};
use process::{
    middleware::open_config::{ConfigMiddleware, ConfigPathProvider},
    Middleware,
};

struct Provider(Cell<usize>);
impl ConfigPathProvider for Provider {
    fn get_config_path(&self) -> &Path {
        self.0.set(self.0.get() + 1);
        Path::new("/tmp")
    }
}

fn main() {
    const ITERATIONS: usize = 200_000;
    let provider = Provider(Cell::new(0));
    let middleware = ConfigMiddleware::new(&provider);
    let mut dispatch = |_| {};
    // Warm filesystem and code caches before collecting samples.
    for _ in 0..1000 {
        black_box(middleware.next(
            black_box(Event::caused_by(1, EventType::Heartbeat)),
            &mut dispatch,
        ));
    }
    provider.0.set(0);
    let mut samples = Vec::new();
    for _ in 0..11 {
        let start = Instant::now();
        for _ in 0..ITERATIONS {
            black_box(middleware.next(
                black_box(Event::caused_by(1, EventType::Heartbeat)),
                &mut dispatch,
            ));
        }
        samples.push(start.elapsed().as_nanos());
    }
    println!("{{\"iterations_per_sample\":{ITERATIONS},\"samples_ns\":{samples:?},\"config_path_lookups\":{}}}", provider.0.get());
}
