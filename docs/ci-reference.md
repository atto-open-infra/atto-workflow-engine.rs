# CI reference model

A deterministic in-memory reference scheduler for CI jobs. Authenticated ingress, worker authentication, monotonic time, persistence, bounded queues, sandboxing, GitHub Checks API and worker retirement are external obligations; this code does not execute arbitrary programs. Built is not verified or authorized.

Run `cargo test --locked --offline`. No external dependencies. Rust 1.70+ is the intended minimum; local execution has not been verified. AI-assisted contribution.
