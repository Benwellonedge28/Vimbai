# Ownership

This file owns the transformation module surface contract for Integrations `transformation`. The planned target `src/transformation/mod.rs` appears in the [pinned master](../../INTEGRATIONS-DESIGN.md) at source line 997.

Exact planned placement: [pinned master](../../INTEGRATIONS-DESIGN.md) at source line 997; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines.

# Invariants

Round-trip raw provenance and qualification. Never silently substitute exchange rates, dates or unknown classifications; a mapped row is not a booked transaction. Expose the mapped local interfaces: `expressions/`, `mapping/`, `normalization/`, `provenance/`, `transformation_context.rs`, `transformation_pipeline.rs`, `transformation_plan.rs`, `transformation_result.rs`, `transformation_revision.rs`, `validation/`. Importing does not call a provider, dispatch delivery or apply effects.

Reconciliation rule: Transformation namespace retains mapping, normalization, provenance and validation descriptors keyed by source and revision; transformed result is not business acceptance. Direct child contracts: `expressions/mod.rs`, `mapping/mod.rs`, `normalization/mod.rs`, `provenance/mod.rs`, `transformation_context.rs`, `transformation_pipeline.rs`, `transformation_plan.rs`, `transformation_result.rs`, `transformation_revision.rs`, `validation/mod.rs`.

# Integration

```text
authorized source documents and mapping edition
   ↓
transformation module surface
   ↓
typed import staging and business-owner intake
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible transformation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnknownMapping`, `InvalidUnit`, `RequiredFieldMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_row_id`, `mapping_revision`, `original_value`, `unit_code`, `row_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Fixture transformation plan P and result R exist with validation NotRun; report preserves revision links and unverified qualification.

Apply [I02](../../INTEGRATIONS-ACCEPTANCE-169.md#i02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
