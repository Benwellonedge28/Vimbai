<!-- Change tracking / change descriptor; planned design only, no implementation claimed. -->

# Ownership

This file owns the change descriptor contract for Offline Sync `change_tracking`. The planned target `src/change_tracking/change_descriptor.rs` appears in the [pinned master](../../OFFLINE-SYNC-DESIGN.md) at source line 883.

# Does not own

This file does not own Book profile selection, identity or grant issuance, security primitives, accounting, ledger posting or durable transaction implementation. No protected effect is executed here.

# Invariants

Separate local save, transport acceptance, durable sync storage, owner application and posting. Resolve unknown effects by original scoped ID; same identity with changed payload is conflict, not retry. For change descriptor, bind the change tracking record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states. Keep locally recorded, staged, independently accepted and historical states distinct. This companion cannot initiate sync, replication, or owner effects.

# Integration

~~~text
source operation and versioned change references
   ↓
Change tracking / change descriptor
   ↓
authorized delivery and qualified effect lookup
~~~

# Scalability

No semantic limit is imposed on eligible change descriptor work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PayloadConflict`, `OutcomeUnknown`, `SequenceGap`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `change_digest_ref`, `stream_sequence`, `causal_ref`, `outcome_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/change_tracking/change_descriptor.rs, use an isolated fixture for this contract: For change descriptor, bind the change tracking record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
