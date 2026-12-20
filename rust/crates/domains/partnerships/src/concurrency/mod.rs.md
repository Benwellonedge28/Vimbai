<!-- Src Concurrency composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src concurrency module surface and declared child composition, including `agreement_amendment_guard.rs`, `appropriation_guard.rs`, `capital_commitment_guard.rs`, `conflict_classification.rs`, `contribution_identity_guard.rs`, `dissolution_guard.rs`, `expected_version.rs`, `group_contribution_guard.rs`, `group_cycle_guard.rs`, `group_membership_guard.rs`, `operation_identity.rs`, `partner_admission_guard.rs`, `partner_withdrawal_guard.rs`, `reconciliation_binding.rs`. The pinned owner design declares `src/concurrency/mod.rs` at line 2132.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Keep original identity and evidence across interruptions; restored state is read-only until fresh authority and crosswalk verification succeed. Expose the mapped local interfaces: `agreement_amendment_guard.rs`, `appropriation_guard.rs`, `capital_commitment_guard.rs`, `conflict_classification.rs`, `contribution_identity_guard.rs`, `dissolution_guard.rs`, `expected_version.rs`, `group_contribution_guard.rs`, `group_cycle_guard.rs`, `group_membership_guard.rs`, `operation_identity.rs`, `partner_admission_guard.rs`, `partner_withdrawal_guard.rs`, `payout_entitlement_guard.rs`, `reconciliation_binding.rs`, `settlement_guard.rs`. Merely importing the module performs no persistence, notification or payment. Keep the previously verified interfaces `agreement_amendment_guard.rs`, `appropriation_guard.rs`, `capital_commitment_guard.rs`, `conflict_classification.rs`, `contribution_identity_guard.rs`, `dissolution_guard.rs`, `expected_version.rs`, `group_contribution_guard.rs`, `group_cycle_guard.rs`, `group_membership_guard.rs`, `operation_identity.rs`, `partner_admission_guard.rs`, `partner_withdrawal_guard.rs`, `reconciliation_binding.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
versioned legacy records and original operation evidence
   ↓
Src Concurrency composition boundary
   ↓
storage adapter, recovery and migration review
~~~

# Scalability

No semantic limit is imposed on eligible concurrency module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SourceLinkMismatch`, `CommitUnknown`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `target_revision`, `original_operation_id`, `writer_epoch`, `resume_cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Fail after durable contribution application but before reply. A lookup by original operation returns the same result; changing linked partner during cutover blocks migration despite equal totals. Exercise the composition with the verified neighboring interfaces `agreement_amendment_guard.rs`, `appropriation_guard.rs`, `capital_commitment_guard.rs`, `conflict_classification.rs`, `contribution_identity_guard.rs`, `dissolution_guard.rs`, `expected_version.rs`, `group_contribution_guard.rs`, `group_cycle_guard.rs`, `group_membership_guard.rs`, `operation_identity.rs`, `partner_admission_guard.rs`, `partner_withdrawal_guard.rs`, `reconciliation_binding.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
