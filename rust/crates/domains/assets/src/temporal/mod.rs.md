<!-- Src Temporal composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src temporal module surface and declared child composition, including `as_of_measurement.rs`, `backdated_events.rs`, `effective_dates.rs`, `future_events.rs`, `historical_reconstruction.rs`, `recorded_dates.rs`, `restatement.rs`, `temporal_consistency.rs`. The pinned owner design declares `src/temporal/mod.rs` at line 697.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Separate service status and estimated measurement from an independent Posting receipt. Disclosures must be approved and match correct scope and cutoff. Expose the mapped local interfaces: `as_of_measurement.rs`, `backdated_events.rs`, `effective_dates.rs`, `future_events.rs`, `historical_reconstruction.rs`, `recorded_dates.rs`, `restatement.rs`, `temporal_consistency.rs`. Importing the module commits nothing and changes no authority. Keep the previously verified interfaces `as_of_measurement.rs`, `backdated_events.rs`, `effective_dates.rs`, `future_events.rs`, `historical_reconstruction.rs`, `recorded_dates.rs`, `restatement.rs`, `temporal_consistency.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
verified asset records and scoped Accounting references
   ↓
Src Temporal composition boundary
   ↓
ledger receipt qualification and authorized reporting
~~~

# Scalability

No semantic limit is imposed on eligible temporal module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PostingUnresolved`, `ScopeDenied`, `EditionMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `asset_revision`, `evidence_ref`, `recognition_ref`, `posting_receipt_ref`, `cutoff`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A physically accepted asset and matching journal text have no durable receipt. It appears in the asset register, not as a confirmed posting. Exercise the composition with the verified neighboring interfaces `as_of_measurement.rs`, `backdated_events.rs`, `effective_dates.rs`, `future_events.rs`, `historical_reconstruction.rs`, `recorded_dates.rs`, `restatement.rs`, `temporal_consistency.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
