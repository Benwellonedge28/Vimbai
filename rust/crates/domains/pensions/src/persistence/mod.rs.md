<!-- Src Persistence interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `benefit_repository.rs`, `contribution_repository.rs`, `entitlement_repository.rs`, `history_repository.rs`, `membership_repository.rs`, `pagination.rs`, `persistence_error.rs`, `query_contract.rs`, `repository_contract.rs`, `scheme_repository.rs`, `settlement_repository.rs`, `snapshot_repository.rs`, `streaming.rs`, `transaction_context.rs`, `valuation_repository.rs`. The pinned owner design declares `src/persistence/mod.rs` at line 2095.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Restored records are not writer authority. Preserve exact source identity and original operation across retries and cutover. Expose only mapped local interfaces: `benefit_repository.rs`, `contribution_repository.rs`, `entitlement_repository.rs`, `history_repository.rs`, `membership_repository.rs`, `pagination.rs`, `persistence_error.rs`, `query_contract.rs`, `repository_contract.rs`, `scheme_repository.rs`, `settlement_repository.rs`, `snapshot_repository.rs`, `streaming.rs`, `transaction_context.rs`, `valuation_repository.rs`. Importing the module does not advance a business state. Verify the declared composition of these previously qualified child contracts: `benefit_repository.rs`, `contribution_repository.rs`, `entitlement_repository.rs`, `history_repository.rs`, `membership_repository.rs`, `pagination.rs`, `persistence_error.rs`, `query_contract.rs`, `repository_contract.rs`, `scheme_repository.rs`, `settlement_repository.rs`, `snapshot_repository.rs`, `streaming.rs`, `transaction_context.rs`, `valuation_repository.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
scoped legacy records with checkpoint and overlay provenance
   ↓
Src Persistence interface composition
   ↓
migration, recovery and verification owners
~~~

# Scalability

No semantic limit is imposed on eligible persistence module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SourceLinkMismatch`, `StaleWriter`, `CommitUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_identity`, `target_identity`, `original_operation_id`, `writer_epoch`, `resume_cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Record counts agree but two members' balances were swapped; block cutover. A replay after losing a committed reply must return the original allocation without a second change. For this module, compare closure over `benefit_repository.rs`, `contribution_repository.rs`, `entitlement_repository.rs`, `history_repository.rs`, `membership_repository.rs`, `pagination.rs`, `persistence_error.rs`, `query_contract.rs`, `repository_contract.rs`, `scheme_repository.rs`, `settlement_repository.rs`, `snapshot_repository.rs`, `streaming.rs`, `transaction_context.rs`, `valuation_repository.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
