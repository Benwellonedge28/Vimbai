# Ownership

This file owns the planned `src/capabilities/mod.rs` responsibility listed in the [Database design](../../DATABASE-DESIGN.md). Separate discovery, negotiation and evidence qualification; no backend may claim support on its own configuration alone.

No Rust source exists here at the verified baseline.

Exact planned placement: [pinned master](../../DATABASE-DESIGN.md) at source line 450; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Ledger Core financial validity, Accounting meaning, authorization policy, secret issuance, deployment orchestration or transfer of money. Consume approved controls from their owners.

# Invariants

Separate discovery, negotiation and evidence qualification; no backend may claim support on its own configuration alone. Evaluate the relevant `ProviderId, CapabilityId, BackendEpoch, EvidenceCut, QualificationState` and exact provider/scope epoch before acting. Emit outcome and prescribed evidence at the same qualified cut. Configuration, telemetry or a successful transport acknowledgement cannot replace durable mutation evidence.

Reconciliation rule: Capability catalogue preserves declared backend support separately from actual conformance test grade. Direct child contracts: `backend_capability.rs`, `capability_negotiation.rs`, `capability_registry.rs`, `capability_validation.rs`, `isolation_capability.rs`, `recovery_capability.rs`, `streaming_capability.rs`, `transaction_capability.rs`.

# Integration

```text
Provider manifest and qualified evidence
   ↓
Database adapter capabilities/mod
   ↓
Admission decision for the requested storage method
```

Preserve the legacy route until equivalence is verified. Do not fall back to another store or weaker semantics on insufficiency.

# Scalability

No semantic limit is imposed on total scoped operations or version history. Use declared per-work budgets, fairness, bounded queues and resumable scans; return an explicit exhaustion or incomplete status instead of silently truncating.

# Determinism

For the same scoped inputs, qualified evidence and held revision, produce the same decision. Measure physical timers with a supplied monotonic source and keep them out of logical effect identity. Resolve approved ordering independently of worker scheduling.

# Resource safety

Use safe Rust and cancellation-aware acquisition; close or quarantine tainted connections and release reservations once. Redact diagnostics before exposure and verify active generation before publishing staged maintenance.

# Errors

Distinguish `UnsupportedCapability, UnknownCapability or StaleEvidence` and malformed data. Preserve original operation ID and request phase for uncertain write outcomes. Avoid leaking identifiers across scopes; never retry an unresolved effect as a new write.

# Serialization

Version the applicable `ProviderId, CapabilityId, BackendEpoch, EvidenceCut, QualificationState` with typed units and stable opaque identities. Separate observed, declared, unknown and unavailable; preserve values including explicit zero. Credentials and raw payloads do not enter serialized operational telemetry.

# Testing

File-specific proposed acceptance (NotRun): Fake adapter declares transactions but hosted suite not executed; report declaration and hosted NotRun.

Run [DB108-01](../../DATABASE-OPERATIONS-ACCEPTANCE-108.md#db108-01) and focused positive/negative checks for this rule: Separate discovery, negotiation and evidence qualification; no backend may claim support on its own configuration alone. Verify observable outcomes and evidence links rather than display strings only. New contract tests are NotRun.
