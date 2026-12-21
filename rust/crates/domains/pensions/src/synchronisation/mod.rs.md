<!-- Src Synchronisation interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `beneficiary_conflict.rs`, `change_dependencies.rs`, `conflict_classification.rs`, `contribution_conflict.rs`, `entitlement_conflict.rs`, `federation_reference.rs`, `membership_conflict.rs`, `merge_policy.rs`, `pension_change.rs`, `reconciliation_request.rs`, `revision_reference.rs`, `rule_version_conflict.rs`, `settlement_conflict.rs`, `synchronisation_contract.rs`. The pinned owner design declares `src/synchronisation/mod.rs` at line 2176.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Restored records are not writer authority. Preserve exact source identity and original operation across retries and cutover. Expose only mapped local interfaces: `beneficiary_conflict.rs`, `change_dependencies.rs`, `conflict_classification.rs`, `contribution_conflict.rs`, `entitlement_conflict.rs`, `federation_reference.rs`, `membership_conflict.rs`, `merge_policy.rs`, `pension_change.rs`, `reconciliation_request.rs`, `revision_reference.rs`, `rule_version_conflict.rs`, `settlement_conflict.rs`, `synchronisation_contract.rs`. Importing the module does not advance a business state. Verify the declared composition of these previously qualified child contracts: `beneficiary_conflict.rs`, `change_dependencies.rs`, `conflict_classification.rs`, `contribution_conflict.rs`, `entitlement_conflict.rs`, `federation_reference.rs`, `membership_conflict.rs`, `merge_policy.rs`, `pension_change.rs`, `reconciliation_request.rs`, `revision_reference.rs`, `rule_version_conflict.rs`, `settlement_conflict.rs`, `synchronisation_contract.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
scoped legacy records with checkpoint and overlay provenance
   ↓
Src Synchronisation interface composition
   ↓
migration, recovery and verification owners
~~~

# Scalability

No semantic limit is imposed on eligible synchronisation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SourceLinkMismatch`, `StaleWriter`, `CommitUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_identity`, `target_identity`, `original_operation_id`, `writer_epoch`, `resume_cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Record counts agree but two members' balances were swapped; block cutover. A replay after losing a committed reply must return the original allocation without a second change. For this module, compare closure over `beneficiary_conflict.rs`, `change_dependencies.rs`, `conflict_classification.rs`, `contribution_conflict.rs`, `entitlement_conflict.rs`, `federation_reference.rs`, `membership_conflict.rs`, `merge_policy.rs`, `pension_change.rs`, `reconciliation_request.rs`, `revision_reference.rs`, `rule_version_conflict.rs`, `settlement_conflict.rs`, `synchronisation_contract.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
