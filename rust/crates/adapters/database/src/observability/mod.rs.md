# Ownership

This file owns the planned `src/observability/mod.rs` responsibility listed in the [Database design](../../DATABASE-DESIGN.md). Expose health, metrics and tracing without allowing an observer to mutate records or provide an authorization decision.

No Rust source exists here at the verified baseline.

[choose.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/choose.rs) has a configured provider label without a connection probe. Provider selection, connection identity and financial readiness must remain distinct.

Exact planned placement: [pinned master](../../DATABASE-DESIGN.md) at source line 3084; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Ledger Core financial validity, Accounting meaning, authorization policy, secret issuance, deployment orchestration or transfer of money. Consume approved controls from their owners.

# Invariants

Expose health, metrics and tracing without allowing an observer to mutate records or provide an authorization decision. Evaluate the relevant `MetricId, ProviderEpoch, ObservationTime, CoverageState, EvidenceRef` and exact provider/scope epoch before acting. Emit outcome and prescribed evidence at the same qualified cut. Configuration, telemetry or a successful transport acknowledgement cannot replace durable mutation evidence.

Reconciliation rule: Observability catalogue reports health, metrics and trace coverage independently of backend conformance qualification. Direct child contracts: `health/mod.rs`, `metric_definition.rs`, `metrics/mod.rs`, `observation_context.rs`, `tracing/mod.rs`.

# Integration

```text
Safe provider probe and qualified measurements
   ↓
Database adapter observability/mod
   ↓
Health/status monitor or trace consumer
```

Preserve the legacy route until equivalence is verified. Do not fall back to another store or weaker semantics on insufficiency.

# Scalability

No semantic limit is imposed on total scoped operations or version history. Use declared per-work budgets, fairness, bounded queues and resumable scans; return an explicit exhaustion or incomplete status instead of silently truncating.

# Determinism

For the same scoped inputs, qualified evidence and held revision, produce the same decision. Measure physical timers with a supplied monotonic source and keep them out of logical effect identity. Resolve approved ordering independently of worker scheduling.

# Resource safety

Use safe Rust and cancellation-aware acquisition; close or quarantine tainted connections and release reservations once. Redact diagnostics before exposure and verify active generation before publishing staged maintenance.

# Errors

Distinguish `ProbeNotRun, StaleEvidence or UnverifiedIdentity` and malformed data. Preserve original operation ID and request phase for uncertain write outcomes. Avoid leaking identifiers across scopes; never retry an unresolved effect as a new write.

# Serialization

Version the applicable `MetricId, ProviderEpoch, ObservationTime, CoverageState, EvidenceRef` with typed units and stable opaque identities. Separate observed, declared, unknown and unavailable; preserve values including explicit zero. Credentials and raw payloads do not enter serialized operational telemetry.

# Testing

File-specific proposed acceptance (NotRun): Fake health OK, metrics absent and traces NotRun; preserve each state without universal readiness.

Run [DB108-07](../../DATABASE-OPERATIONS-ACCEPTANCE-108.md#db108-07) and focused positive/negative checks for this rule: Expose health, metrics and tracing without allowing an observer to mutate records or provide an authorization decision. Verify observable outcomes and evidence links rather than display strings only. New contract tests are NotRun.
