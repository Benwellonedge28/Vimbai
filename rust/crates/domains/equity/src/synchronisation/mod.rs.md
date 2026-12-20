<!-- Src Synchronisation interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `authoritative_confirmation.rs`, `conflict_contract.rs`, `offline_eligibility.rs`, `operation_identity.rs`, `ownership_authority.rs`, `provisional_state.rs`, `reconciliation.rs`, `recovery_binding.rs`. The pinned owner design declares `src/synchronisation/mod.rs` at line 1294.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Preserve legal dates, ownership history and legacy IDs; compare joins and exact amounts, not just totals. Retry only original scoped action. Expose the mapped local interfaces: `authoritative_confirmation.rs`, `conflict_contract.rs`, `offline_eligibility.rs`, `operation_identity.rs`, `ownership_authority.rs`, `provisional_state.rs`, `reconciliation.rs`, `recovery_binding.rs`. Importing the module commits nothing and changes no authority. Verify the declared composition of these previously qualified child contracts: `authoritative_confirmation.rs`, `conflict_contract.rs`, `offline_eligibility.rs`, `operation_identity.rs`, `ownership_authority.rs`, `provisional_state.rs`, `reconciliation.rs`, `recovery_binding.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
scoped durable record history and original operation proof
   ↓
Src Synchronisation interface composition
   ↓
historical reconciliation and migration owners
~~~

# Scalability

No semantic limit is imposed on eligible synchronisation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrosswalkMismatch`, `StaleWriter`, `CommitUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `source_record_id`, `target_record_id`, `checkpoint`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two share registers total the same units with different holder assignments. Block cutover and retain history unchanged until reconciled. For this module, compare closure over `authoritative_confirmation.rs`, `conflict_contract.rs`, `offline_eligibility.rs`, `operation_identity.rs`, `ownership_authority.rs`, `provisional_state.rs`, `reconciliation.rs`, `recovery_binding.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
