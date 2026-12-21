# Ownership

This file owns the transformation / expressions module surface contract for Integrations `transformation/expressions`. The planned target `src/transformation/expressions/mod.rs` appears in the [pinned master](../../../INTEGRATIONS-DESIGN.md) at source line 1027.

Exact planned placement: [pinned master](../../../INTEGRATIONS-DESIGN.md) at source line 1027; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines.

# Invariants

Round-trip raw provenance and qualification. Never silently substitute exchange rates, dates or unknown classifications; a mapped row is not a booked transaction. Expose the mapped local interfaces: `evaluation_binding.rs`, `execution_budget.rs`, `expression_contract.rs`, `expression_validation.rs`. Importing does not call a provider, dispatch delivery or apply effects.

Reconciliation rule: Expression facade keeps declared expression revision, validation record and execution budget distinct; listing a validated expression is not evidence of evaluation. Direct child contracts: `evaluation_binding.rs`, `execution_budget.rs`, `expression_contract.rs`, `expression_validation.rs`.

# Integration

```text
authorized source documents and mapping edition
   ↓
transformation / expressions module surface
   ↓
typed import staging and business-owner intake
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible transformation / expressions module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnknownMapping`, `InvalidUnit`, `RequiredFieldMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_row_id`, `mapping_revision`, `original_value`, `unit_code`, `row_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Synthetic expression E has validation record and budget 4 but no measured result; facade reports validation and unknown evaluation outcome.

Apply [I02](../../../INTEGRATIONS-ACCEPTANCE-169.md#i02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
