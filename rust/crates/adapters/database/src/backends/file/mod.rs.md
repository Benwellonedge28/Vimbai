# Ownership

This file owns the planned `src/backends/file/mod.rs` responsibility in the [Database design](../../../DATABASE-DESIGN.md). Expose approved compatibility uses without selecting this backend as a fallback for hosted writes.

No Rust source exists at this planned path in the verified revision.

[file.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/file.rs) writes a .writing candidate, synchronizes the candidate file and then renames it after a deadline check; that path does not show synchronization of the containing directory after rename or a cross-process lock.

Exact planned placement: [pinned master](../../../DATABASE-DESIGN.md) at source line 840; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own application access policy, cryptographic primitives, authority issuance, source-domain accounting meaning or the business decision to post or move money.

# Invariants

Expose approved compatibility uses without selecting this backend as a fallback for hosted writes. Qualify the applicable `FileGeneration, ExpectedHead, EffectId, ManifestRef` at current scope, role and provider epoch. Return typed observed state and evidence; no alternate provider or weaker behavior is selected after a refusal.

Reconciliation rule: The file adapter reports only its documented capabilities and preserves last verified archive revision if a replacement is incomplete. Direct child contracts: `atomic_replace.rs`, `compatibility.rs`, `file_format.rs`, `file_locking.rs`, `file_reader.rs`, `file_writer.rs`, `filesystem_binding.rs`, `integrity_verification.rs`, `interrupted_write_recovery.rs`, `legacy_file_backend.rs`, `migration_source.rs`.

# Integration

```text
Authorized legacy file operations
   ↓
Database adapter backends/file/mod
   ↓
File compatibility or migration receipt
```

Maintain existing route and data schema compatibility until independent provider parity evidence exists. A new named module alone does not qualify support.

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

File-specific proposed acceptance (NotRun): Read file revision R2 after an incomplete candidate R3; expect R2 retained and R3 unqualified.

Run [DB109-03](../../../DATABASE-PROVIDER-ACCEPTANCE-109.md#db109-03) and module-specific checks for this rule: Expose approved compatibility uses without selecting this backend as a fallback for hosted writes. Use real supported provider fixtures for storage qualification; simulated success is insufficient. New behavior is NotRun.
