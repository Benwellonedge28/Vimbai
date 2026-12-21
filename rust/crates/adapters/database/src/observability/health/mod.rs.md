# Ownership

This file owns the planned `src/observability/health/mod.rs` responsibility listed in the [Database design](../../../DATABASE-DESIGN.md). Compose degraded, ready, blocked and unknown with required stage evidence, not a single success boolean.

No Rust source exists here at the verified baseline.

Exact planned placement: [pinned master](../../../DATABASE-DESIGN.md) at source line 3108; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Ledger Core financial validity, Accounting meaning, authorization policy, secret issuance, deployment orchestration or transfer of money. Consume approved controls from their owners.

# Invariants

Compose degraded, ready, blocked and unknown with required stage evidence, not a single success boolean. Evaluate the relevant `MetricId, ProviderEpoch, ObservationTime, CoverageState, EvidenceRef` and exact provider/scope epoch before acting. Emit outcome and prescribed evidence at the same qualified cut. Configuration, telemetry or a successful transport acknowledgement cannot replace durable mutation evidence.

Reconciliation rule: Database health descriptor reports supplied process and backend observation independently of tested durability and financial guarantees. Direct child contracts: `capacity_health.rs`, `connectivity_health.rs`, `health_evidence.rs`, `integrity_health.rs`, `schema_health.rs`.

# Integration

```text
Safe provider probe and qualified measurements
   ↓
Database adapter observability/health/mod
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

File-specific proposed acceptance (NotRun): Fake process healthy, persistence test NotRun; return healthy and persistence unqualified.

Run [DB108-07](../../../DATABASE-OPERATIONS-ACCEPTANCE-108.md#db108-07) and focused positive/negative checks for this rule: Compose degraded, ready, blocked and unknown with required stage evidence, not a single success boolean. Verify observable outcomes and evidence links rather than display strings only. New contract tests are NotRun.
