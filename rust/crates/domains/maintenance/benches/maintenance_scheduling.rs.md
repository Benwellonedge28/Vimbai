# Ownership

This file owns the maintenance scheduling contract for Maintenance `benches`. The planned target `benches/maintenance_scheduling.rs` appears in the [pinned master](../MAINTENANCE-DESIGN.md) at source line 3704.


Exact planned placement: [pinned master](../MAINTENANCE-DESIGN.md) at source line 3704; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own equipment actuation, asset title, stock authority, financial recognition, posting or supplier settlement.

# Invariants

Fixtures test record state and evidence only, not equipment operation or control. Instrument bounded processing and preserve no-effect conditions. Use synthetic maintenance scheduling fixtures, verify exact expected outcome and no unintended writes. No physical equipment operations, live money effects or external test targets.

Reconciliation rule: Benchmark retrieval of supplied office chair service appointment records by date and ID, without dispatch or authorization; distinguish tentative from confirmed records.

# Integration

```text
isolated safe synthetic records
   ↓
maintenance scheduling
   ↓
maintenance compatibility and fixture review
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible maintenance scheduling work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `FixtureUnavailable`, `NotRun`, `SafetyEvidenceMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `fixture_id`, `expected_stage`, `observed_owner_ref`, `status_kind`, `budget_profile`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific acceptance (NotRun): Create two synthetic office appointment records at the same displayed date with one tentative and one independently confirmed; query twice and retain both statuses and unchanged revisions. Include a failed office furniture record-review observation; no release is inferred or recorded.

Apply [M04](../MAINTENANCE-ACCEPTANCE-176.md#m04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
