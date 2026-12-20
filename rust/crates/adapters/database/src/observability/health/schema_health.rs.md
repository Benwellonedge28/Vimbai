<!-- Database schema health; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/observability/health/schema_health.rs` responsibility listed in the Database design. Compare authorized schema revision and compatibility mode against observed provider with explicit deployment constraints. No Rust source exists here at the verified baseline.

# Does not own

This file does not own Ledger Core financial validity, Accounting meaning, authorization policy, secret issuance, deployment orchestration or transfer of money. Consume approved controls from their owners; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Compare authorized schema revision and compatibility mode against observed provider with explicit deployment constraints. Evaluate the relevant `MetricId, ProviderEpoch, ObservationTime, CoverageState, EvidenceRef` and exact provider/scope epoch before acting. Emit outcome and prescribed evidence at the same qualified cut. Configuration, telemetry or a successful transport acknowledgement cannot replace durable mutation evidence.

# Integration

~~~text
Safe provider probe and qualified measurements
   ↓
Database schema health
   ↓
Health/status monitor or trace consumer
~~~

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

**Proposed; NotRun.** **Observability / NotRun.** The configured provider name is shown while its connection check fails. Connectivity cannot report green, and a subsequent reachable wrong-schema database cannot report Ready. Neither status exposes connection secrets. Separately verify this schema health read model reports unavailable rather than making an unqualified owner result appear complete.
