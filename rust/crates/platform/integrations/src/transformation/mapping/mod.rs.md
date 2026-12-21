# Ownership

This file owns the transformation / mapping module surface contract for Integrations `transformation/mapping`. The planned target `src/transformation/mapping/mod.rs` appears in the [pinned master](../../../INTEGRATIONS-DESIGN.md) at source line 1005.

Exact planned placement: [pinned master](../../../INTEGRATIONS-DESIGN.md) at source line 1005; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines.

# Invariants

Round-trip raw provenance and qualification. Never silently substitute exchange rates, dates or unknown classifications; a mapped row is not a booked transaction. Expose the mapped local interfaces: `account_mapping.rs`, `classification_mapping.rs`, `currency_mapping.rs`, `document_mapping.rs`, `enumeration_mapping.rs`, `field_mapping.rs`, `identifier_mapping.rs`, `mapping_profile.rs`, `mapping_registry.rs`, `record_mapping.rs`, `relationship_mapping.rs`. Importing does not call a provider, dispatch delivery or apply effects.

Reconciliation rule: The mapping facade retains source record fields and mapping-edition candidates separately from actual transformed accepted data. Direct child contracts: `account_mapping.rs`, `classification_mapping.rs`, `currency_mapping.rs`, `document_mapping.rs`, `enumeration_mapping.rs`, `field_mapping.rs`, `identifier_mapping.rs`, `mapping_profile.rs`, `mapping_registry.rs`, `record_mapping.rs`, `relationship_mapping.rs`.

# Integration

```text
authorized source documents and mapping edition
   ↓
transformation / mapping module surface
   ↓
typed import staging and business-owner intake
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible transformation / mapping module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnknownMapping`, `InvalidUnit`, `RequiredFieldMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_row_id`, `mapping_revision`, `original_value`, `unit_code`, `row_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Read fictional source label X mapped to proposed Y under version 1; retain raw X and proposed Y with review unresolved.

Apply [I02](../../../INTEGRATIONS-ACCEPTANCE-169.md#i02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
