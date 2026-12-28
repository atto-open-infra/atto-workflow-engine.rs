# atto-workflow-engine.rs

Durable workflow execution. Public reusable component of [Atto Open Infra](https://github.com/atto-open-infra). Initial design; capabilities are planned, not verified.

## Architecture and interfaces

Define workflow identity, versioned continuation state, activity dispatch, retries, compensation and replay. Persist decisions before dispatch; distinguish deterministic replay from external effects.

Expose typed Rust APIs, explicit errors, versioned formats, bounded resources and cancellation/deadline propagation where applicable. Add Atto-native interfaces and stable C ABI where justified.

## Proposed dependencies

- [atto-timers.rs](https://github.com/atto-open-infra/atto-timers.rs)
- [atto-inbox-outbox.rs](https://github.com/atto-open-infra/atto-inbox-outbox.rs)
- [atto-idempotency.rs](https://github.com/atto-open-infra/atto-idempotency.rs)

No private Atto Infra dependencies. Product control planes and billing are out of scope.

## Correctness and qualification

Test crash at every transition, workflow upgrades and duplicate activity delivery; never promise exactly-once external effects. Specify failure assumptions, safety, liveness and resource bounds. Add deterministic simulation, negative tests, concurrency tests and formal models where applicable. Publish executable conformance evidence; distinguish unexecuted from passing tests.

## Security and resource management

Validate untrusted inputs, enforce authority at mutation boundaries, protect tenant data and bound memory, queues and retries. Define cleanup on cancellation and failure.

## Language policy

Rust first; progressively adopt Atto as compiler and runtime support mature. Atto guest code must be fully AOT compiled and zero-GC capable, with deterministic reclamation and single/multithread parity where applicable.

**Python is blacklisted.** No Python source, scripts, tests, benchmarks, notebooks, generators, build tooling, CI automation or Python runtime/package dependencies. Use Rust, Atto, shell or declarative tooling.

## Roadmap

1. Specify interfaces, state transitions and invariants.
2. Implement Rust reference and deterministic tests.
3. Qualify crash recovery, resource bounds and interoperability.
4. Add Atto implementations or bindings and compare conformance.
5. Publish versioned releases and reproducible benchmarks.

## Contributing

Build instructions will be published when code exists. Use pull requests and identify AI model/flavor in AI-assisted commits and PR metadata. Do not claim production readiness without evidence.

## Language-native durable computing and self-hosting

Implement public Atto core/std-library contracts defined in atto-spec; support serializable continuations, idempotent effects and recovery latency. Stable typed actor identities partition computation and persistent state independently of physical placement. Support local execution first, then self-hosted multi-node sharding, fenced migration and recovery without application rewrites or hidden weakening of failure guarantees. Per-actor SQLite, incremental LTX or equivalent replication, local disk, bucket adapters (S3/R2/GCS and others), and peer replication are optional explicit durability profiles. Distinguish sharding, replication and ownership. No mandatory Kubernetes, OCI, external database or collector; integrate into a single-binary distribution where applicable. Public components never require private infrastructure.

## Implementation and telemetry gates

Rust first, progressively adopt Atto; full AOT, zero-GC capable deterministic reclamation, no interpreter fallback; JIT only for optimization/instrumentation. Python is blacklisted in source, tests, scripts, build and CI; enforce automatically. Pin dependencies, use least privilege, record AI provenance and qualify negative tests, cancellation and bounded resources. Use atto-telemetry.rs for bounded OpenTelemetry instrumentation of serializable continuations, idempotent effects and recovery latency; propagate W3C context, link durable segments, redact secrets, bound cardinality and isolate tenants. Optional OTLP export must not compromise correctness. Distinguish planned, implemented and verified capabilities.
