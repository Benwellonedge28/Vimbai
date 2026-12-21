<!-- Src Temporal composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src temporal module surface and declared child composition, including `calendar_reference.rs`, `date_binding.rs`, `duration_binding.rs`, `effective_date_binding.rs`, `fiscal_period_binding.rs`, `interval_binding.rs`, `reporting_period_binding.rs`, `temporal_precision.rs`, `temporal_verification.rs`, `time_binding.rs`, `timestamp_binding.rs`, `timezone_binding.rs`, `utc_offset_binding.rs`. The pinned owner design declares `src/temporal/mod.rs` at line 846.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Round-trip exact value, currency, scale and presence; null, missing, unknown and zero are distinct. Receipt references require owner verification, not a wire success status. Expose only the mapped local interfaces: `calendar_reference.rs`, `date_binding.rs`, `duration_binding.rs`, `effective_date_binding.rs`, `fiscal_period_binding.rs`, `interval_binding.rs`, `reporting_period_binding.rs`, `temporal_precision.rs`, `temporal_verification.rs`, `time_binding.rs`, `timestamp_binding.rs`, `timezone_binding.rs`, `utc_offset_binding.rs`. Importing starts neither processing nor financial effects. Keep the previously verified interfaces `calendar_reference.rs`, `date_binding.rs`, `duration_binding.rs`, `effective_date_binding.rs`, `fiscal_period_binding.rs`, `interval_binding.rs`, `reporting_period_binding.rs`, `temporal_precision.rs`, `temporal_verification.rs`, `time_binding.rs`, `timestamp_binding.rs`, `timezone_binding.rs`, `utc_offset_binding.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
exact Common types and approved owner evidence
   ↓
Src Temporal composition boundary
   ↓
financial representation and validated readers
~~~

# Scalability

No semantic limit is imposed on eligible temporal module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PrecisionUnsupported`, `UnitMismatch`, `ReceiptUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `exact_decimal`, `currency`, `quantity_unit`, `presence_kind`, `posting_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Round-trip 123456789012345678901.550001 and distinguish absent, explicit null and exact zero. A typed transport success without a ledger receipt cannot be shown as posted. Exercise the composition with the verified neighboring interfaces `calendar_reference.rs`, `date_binding.rs`, `duration_binding.rs`, `effective_date_binding.rs`, `fiscal_period_binding.rs`, `interval_binding.rs`, `reporting_period_binding.rs`, `temporal_precision.rs`, `temporal_verification.rs`, `time_binding.rs`, `timestamp_binding.rs`, `timezone_binding.rs`, `utc_offset_binding.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
