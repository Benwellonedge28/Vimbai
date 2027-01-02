<!-- Src Retention composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src retention module surface and declared child composition, including `backup_retention.rs`, `eligibility.rs`, `evidence.rs`, `legal_hold_reference.rs`, `policy_reference.rs`, `snapshot_retention.rs`. The pinned owner design declares `src/retention/mod.rs` at line 1581.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Restored data and writer authority are separate. Retain unsynced edits as pending and reconcile by their original operation IDs; do not restore grants from a backup. Expose only these mapped local interfaces: `backup_retention.rs`, `disposal_request.rs`, `eligibility.rs`, `evidence.rs`, `legal_hold_reference.rs`, `policy_reference.rs`, `snapshot_retention.rs`. Importing the module changes no authority or durable state. Keep the previously verified interfaces `backup_retention.rs`, `eligibility.rs`, `evidence.rs`, `legal_hold_reference.rs`, `policy_reference.rs`, `snapshot_retention.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
verified Book snapshot and current authority
   ↓
Src Retention composition boundary
   ↓
isolated restore and explicit writer activation review
~~~

# Scalability

No semantic limit is imposed on eligible retention module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RestoreUnverified`, `StaleWriter`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `snapshot_revision`, `backup_ref`, `original_operation_id`, `writer_epoch`, `evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Restore yesterday's Book to a new device after access was revoked. The restore grants no write authority and the archive does not reactivate sync or posting. Exercise the composition with the verified neighboring interfaces `backup_retention.rs`, `eligibility.rs`, `evidence.rs`, `legal_hold_reference.rs`, `policy_reference.rs`, `snapshot_retention.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.

## As built, 2027-01-02

Built in `mod.rs`.
