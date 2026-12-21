# Ownership

This file owns the large equipment population contract for Maintenance `benches`. The planned target `benches/large_equipment_population.rs` appears in the [pinned master](../MAINTENANCE-DESIGN.md) at source line 3708.


Exact planned placement: [pinned master](../MAINTENANCE-DESIGN.md) at source line 3708; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own equipment actuation, asset title, stock authority, financial recognition, posting or supplier settlement.

# Invariants

Fixtures test record state and evidence only, not equipment operation or control. Instrument bounded processing and preserve no-effect conditions. Use synthetic large equipment population fixtures, verify exact expected outcome and no unintended writes. No physical equipment operations, live money effects or external test targets.

Reconciliation rule: Measure paginated retrieval of office furniture register entries and separate completeness from first-page success; the fixture size is not a semantic cap.

# Integration

```text
isolated safe synthetic records
   ↓
large equipment population
   ↓
maintenance compatibility and fixture review
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible large equipment population work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `FixtureUnavailable`, `NotRun`, `SafetyEvidenceMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `fixture_id`, `expected_stage`, `observed_owner_ref`, `status_kind`, `budget_profile`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific acceptance (NotRun): Create 1001 office furniture records, read in pages of 100 and assert exactly 1001 distinct IDs plus unchanged stored revisions and identical replay. Include a failed office furniture record-review observation; no release is inferred or recorded.

Apply [M04](../MAINTENANCE-ACCEPTANCE-176.md#m04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
