<!-- Src Temporal composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src temporal module surface and declared child composition, including `claim_as_of.rs`, `coverage_as_of.rs`, `effective_time.rs`, `historical_reconstruction.rs`, `notification_time.rs`, `occurrence_time.rs`, `policy_as_of.rs`, `recorded_time.rs`. The pinned owner design declares `src/temporal/mod.rs` at line 1110.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Resolve uncertain writes by original operation; verify scoped record mappings before cutover, not just counts. Expose only mapped local interfaces: `claim_as_of.rs`, `coverage_as_of.rs`, `effective_time.rs`, `historical_reconstruction.rs`, `notification_time.rs`, `occurrence_time.rs`, `policy_as_of.rs`, `recorded_time.rs`. Importing the module does not advance a business state. Keep the previously verified interfaces `claim_as_of.rs`, `coverage_as_of.rs`, `effective_time.rs`, `historical_reconstruction.rs`, `notification_time.rs`, `occurrence_time.rs`, `policy_as_of.rs`, `recorded_time.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
durable legacy and current operation evidence
   ↓
Src Temporal composition boundary
   ↓
qualification and corrective review
~~~

# Scalability

No semantic limit is imposed on eligible temporal module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnresolvedOperation`, `SourceLinkMismatch`, `UnsupportedLegacyState`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `source_revision`, `checkpoint`, `effect_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. At restart after a claim decision write but before response, recover the existing decision once. Migration retaining counts but changing beneficiary links is blocked. Exercise the composition with the verified neighboring interfaces `claim_as_of.rs`, `coverage_as_of.rs`, `effective_time.rs`, `historical_reconstruction.rs`, `notification_time.rs`, `occurrence_time.rs`, `policy_as_of.rs`, `recorded_time.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
