<!-- Connection usage; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/observability/metrics/connection_usage.rs` responsibility listed in the Database design. Measure admitted, in-use and waiting leases separately so pressure does not appear as an unreachable provider. The planned target `src/observability/metrics/connection_usage.rs` is declared in its pinned owner design, line 3093.

# Does not own

This file does not own Ledger Core financial validity, Accounting meaning, authorization policy, secret issuance, deployment orchestration or transfer of money. Consume approved controls from their owners.

# Invariants

Measure admitted, in-use and waiting leases separately so pressure does not appear as an unreachable provider. Evaluate the relevant `MetricId, ProviderEpoch, ObservationTime, CoverageState, EvidenceRef` and exact provider/scope epoch before acting. Emit outcome and prescribed evidence at the same qualified cut. Configuration, telemetry or a successful transport acknowledgement cannot replace durable mutation evidence.

# Integration

~~~text
Safe provider probe and qualified measurements
   ↓
Connection usage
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

**Proposed; NotRun.** Fixture expected outcome: The configured provider name is shown while its connection check fails. Connectivity cannot report green, and a subsequent reachable wrong-schema database cannot report Ready. Neither status exposes connection secrets. Module assertion: During a failed provider check report observed connection use independently of nominated provider; a zero-use sample does not stand in for connectivity.
