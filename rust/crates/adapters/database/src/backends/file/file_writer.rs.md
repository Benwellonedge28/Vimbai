<!-- File writer; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/backends/file/file_writer.rs` responsibility in the [Database design](../../../DATABASE-DESIGN.md). Serialize and stage complete candidate, preserve old version until verified publication, and retain stable receipt identity through interruption. No Rust source exists at this planned path in the verified revision. The pinned owner design declares `src/backends/file/file_writer.rs` at line 844.

# Does not own

This file does not own application access policy, cryptographic primitives, authority issuance, source-domain accounting meaning or the business decision to post or move money.

# Invariants

A successful staging write and verified final archive publication are distinct; preserve the previous durable artifact on incomplete work. Serialize and stage complete candidate, preserve old version until verified publication, and retain stable receipt identity through interruption. Qualify the applicable `FileGeneration, ExpectedHead, EffectId, ManifestRef` at current scope, role and provider epoch. Return typed observed state and evidence; no alternate provider or weaker behavior is selected after a refusal.

# Integration

~~~text
Authorized legacy file operations
   ↓
File writer
   ↓
File compatibility or migration receipt
~~~

# Scalability

No semantic limit is imposed on the number of records, Books or historical operations. Constrain execution using configured per-work budgets and stable, cut-bound continuation. An incomplete stream or partial set is not a qualified result.

# Determinism

Use fixed operation identity, authorized scope, expected revision and pinned cut for logical results. Provider scheduling and physical row order never decide posting eligibility, stable projection ordering or migration equivalence.

# Resource safety

Use safe Rust and established provider libraries. Track reservation and cancellation separately from operation outcome; do not leak pooled sessions, raw secrets or unrestricted queries. Stage before irreversible publication and verify isolated evidence.

# Errors

Distinguish `GenerationConflict, VerificationIncomplete or OutcomeUnknown` and invalid input. Known precommit rejection is not identical to unknown post-submit outcome; retain original key and reconcile through verified provider lookup.

# Serialization

Version the relevant `FileGeneration, ExpectedHead, EffectId, ManifestRef`; encode exact IDs, units and Money without rounding, and preserve absent, explicit null and zero. Public provider results expose safe evidence references instead of credentials, connection strings or raw records.

# Testing

**Proposed; NotRun.** Archived integration scenario: File  /  NotRun. Interrupt after staging and before rename; older generation stays active. Interrupt after replacement before durable directory evidence; do not certify power-loss durability merely because readback opens the file. Isolated module check: Send a three-record toy export and stop before finalization. Original verified F1 persists and proposed F2 is not reported as committed.
