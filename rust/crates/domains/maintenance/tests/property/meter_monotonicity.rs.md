# Ownership

This file owns the meter monotonicity verification fixture for Maintenance `tests/property`. The planned target `tests/property/meter_monotonicity.rs` appears in the [pinned master](../../MAINTENANCE-DESIGN.md) at source line 3658.

Exact planned placement: [pinned master](../../MAINTENANCE-DESIGN.md) at source line 3658; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own equipment actuation, asset title, stock authority, financial recognition, posting or supplier settlement.

# Invariants

Fixtures test record state and evidence only, not equipment operation or control. Instrument bounded processing and preserve no-effect conditions. Use synthetic meter monotonicity fixtures, verify exact expected outcome and no unintended writes. No physical equipment operations, live money effects or external test targets.

Reconciliation rule: Record-history testing distinguishes sequentially observed office printer counter values from a corrected or out-of-order observation; original entries remain immutable.

# Integration

```text
isolated safe synthetic records
   ↓
meter monotonicity
   ↓
maintenance compatibility and fixture review
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible meter monotonicity work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `FixtureUnavailable`, `NotRun`, `SafetyEvidenceMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `fixture_id`, `expected_stage`, `observed_owner_ref`, `status_kind`, `budget_profile`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Supply a toy sequence 5, 8, then a correction record 7 referencing 8; keep all three original observations and mark correction separate, no maintenance inference.

Apply [M04](../../MAINTENANCE-ACCEPTANCE-176.md#m04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
