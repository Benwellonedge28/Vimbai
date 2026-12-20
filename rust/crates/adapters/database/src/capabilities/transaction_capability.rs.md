<!-- Transaction capability; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/capabilities/transaction_capability.rs` responsibility listed in the [Database design](../../DATABASE-DESIGN.md). Advertise atomic effect/receipt and read-write behavior independently; a generic transaction claim cannot prove same-commit receipt support. No Rust source exists here at the verified baseline. The pinned owner design declares `src/capabilities/transaction_capability.rs` at line 454.

# Does not own

This file does not own Ledger Core financial validity, Accounting meaning, authorization policy, secret issuance, deployment orchestration or transfer of money. Consume approved controls from their owners.

# Invariants

Advertised transaction support does not cover operations outside the qualified outcome table. Advertise atomic effect/receipt and read-write behavior independently; a generic transaction claim cannot prove same-commit receipt support. Evaluate the relevant `ProviderId, CapabilityId, BackendEpoch, EvidenceCut, QualificationState` and exact provider/scope epoch before acting. Emit outcome and prescribed evidence at the same qualified cut. Configuration, telemetry or a successful transport acknowledgement cannot replace durable mutation evidence.

# Integration

~~~text
Provider manifest and qualified evidence
   ↓
Transaction capability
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

**Proposed; NotRun.** Archived integration scenario: **Capabilities  /  NotRun.** One provider declares transactions but has no atomic receipt test. Treat its generic declaration as insufficient and reject a protected posting requiring a verified atomic receipt before any write. Isolated module check: Configure a synthetic provider to support read snapshots but not write transactions; advertise each capability independently rather than report a blanket true.
