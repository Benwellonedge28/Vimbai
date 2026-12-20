<!-- Adapters/Database storage compaction binding contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/maintenance/optimisation/storage_compaction_binding.rs` responsibility listed in the Database design. Reclaim only eligible generations with holds, read pins and rollback lineage checked; never change original logical values or IDs. No Rust source exists here at the verified baseline.

# Does not own

This file does not own Ledger Core financial validity, Accounting meaning, authorization policy, secret issuance, deployment orchestration or transfer of money. Consume approved controls from their owners; no command execution outside the owning service, security authority, or financial effect.

# Invariants

Reclaim only eligible generations with holds, read pins and rollback lineage checked; never change original logical values or IDs. Evaluate the relevant `MaintenanceId, IntentKind, ExpectedGeneration, BudgetRevision, CheckpointRef` and exact provider/scope epoch before acting. Emit outcome and prescribed evidence at the same qualified cut. Configuration, telemetry or a successful transport acknowledgement cannot replace durable mutation evidence.

# Integration

~~~text
Accepted maintenance policy and current substrate state
   ↓
Adapters/Database storage compaction binding contract
   ↓
Maintenance receipt or staged candidate
~~~

# Scalability

No semantic limit is imposed on total scoped operations or version history. Use declared per-work budgets, fairness, bounded queues and resumable scans; return an explicit exhaustion or incomplete status instead of silently truncating.

# Determinism

For the same scoped inputs, qualified evidence and held revision, produce the same decision. Measure physical timers with a supplied monotonic source and keep them out of logical effect identity. Resolve approved ordering independently of worker scheduling.

# Resource safety

Use safe Rust and cancellation-aware acquisition; close or quarantine tainted connections and release reservations once. Redact diagnostics before exposure and verify active generation before publishing staged maintenance.

# Errors

Distinguish `WindowDenied, PinPresent or VerificationIncomplete` and malformed data. Preserve original operation ID and request phase for uncertain write outcomes. Avoid leaking identifiers across scopes; never retry an unresolved effect as a new write.

# Serialization

Version the applicable `MaintenanceId, IntentKind, ExpectedGeneration, BudgetRevision, CheckpointRef` with typed units and stable opaque identities. Separate observed, declared, unknown and unavailable; preserve values including explicit zero. Credentials and raw payloads do not enter serialized operational telemetry.

# Testing

**Proposed; NotRun.** **Maintenance / NotRun.** Interrupt compaction after staging files while a reader still pins the old generation. Retain the old files, recover using the original job identity, and block promotion until readback proves equal scoped logical records. Verify the storage compaction binding result tracks its own scoped evidence; an unavailable owner result stays unresolved.
