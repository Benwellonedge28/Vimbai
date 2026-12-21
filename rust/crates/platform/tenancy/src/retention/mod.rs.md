<!-- Src Retention composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src retention module surface and declared child composition, including `disposal_validation.rs`, `legal_hold_binding.rs`, `membership_history.rs`, `organisation_history.rs`, `ownership_history.rs`, `relationship_history.rs`, `retention_policy_binding.rs`. The pinned owner design declares `src/retention/mod.rs` at line 1301.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Persist original authority affiliations and effective intervals for replay. Restoring tenant data does not restore access or auto-activate writers; partial migrations remain staged. Expose only these mapped local interfaces: `disposal_validation.rs`, `legal_hold_binding.rs`, `membership_history.rs`, `organisation_history.rs`, `ownership_history.rs`, `relationship_history.rs`, `retention_policy_binding.rs`. Importing the module changes no authority or durable state. Keep the previously verified interfaces `disposal_validation.rs`, `legal_hold_binding.rs`, `membership_history.rs`, `organisation_history.rs`, `ownership_history.rs`, `relationship_history.rs`, `retention_policy_binding.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
legacy crosswalk and original scoped operation evidence
   ↓
Src Retention composition boundary
   ↓
Tenancy lifecycle and migration owners
~~~

# Scalability

No semantic limit is imposed on eligible retention module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrosswalkMismatch`, `StaleWriter`, `CommitUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `target_id`, `writer_epoch`, `original_operation_id`, `checkpoint`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. After a lost revision reply, original ID lookup returns the applied lifecycle revision once. A snapshot with swapped memberships is blocked even if row totals agree. Exercise the composition with the verified neighboring interfaces `disposal_validation.rs`, `legal_hold_binding.rs`, `membership_history.rs`, `organisation_history.rs`, `ownership_history.rs`, `relationship_history.rs`, `retention_policy_binding.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
