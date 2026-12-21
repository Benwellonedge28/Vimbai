<!-- Database capability registry; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/capabilities/capability_registry.rs` responsibility listed in the Database design. Register capability assessment by provider/profile/version; invalidate it on configuration or driver changes rather than retaining stale qualification. No Rust source exists here at the verified baseline.

# Does not own

This file does not own Ledger Core financial validity, Accounting meaning, authorization policy, secret issuance, deployment orchestration or transfer of money. Consume approved controls from their owners; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Register capability assessment by provider/profile/version; invalidate it on configuration or driver changes rather than retaining stale qualification. Evaluate the relevant `ProviderId, CapabilityId, BackendEpoch, EvidenceCut, QualificationState` and exact provider/scope epoch before acting. Emit outcome and prescribed evidence at the same qualified cut. Configuration, telemetry or a successful transport acknowledgement cannot replace durable mutation evidence.

# Integration

~~~text
Provider manifest and qualified evidence
   ↓
Database capability registry
   ↓
Admission decision for the requested storage method
~~~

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

**Proposed; NotRun.** **Capabilities / NotRun.** One provider declares transactions but has no atomic receipt test. Treat its generic declaration as insufficient and reject a protected posting requiring a verified atomic receipt before any write. Separately verify this capability registry read model reports unavailable rather than making an unqualified owner result appear complete.
