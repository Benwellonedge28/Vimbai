# Ownership

This file owns the import / preparation module surface contract for Integrations `import/preparation`. The planned target `src/import/preparation/mod.rs` appears in the [pinned master](../../../INTEGRATIONS-DESIGN.md) at source line 1555.

Exact planned location: [pinned master](../../../INTEGRATIONS-DESIGN.md) line 1555; design only, not implementation or execution evidence.

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines.

# Invariants

Round-trip raw provenance and qualification. Never silently substitute exchange rates, dates or unknown classifications; a mapped row is not a booked transaction. Expose the mapped local interfaces: `mapping_binding.rs`, `schema_binding.rs`, `source_inventory.rs`. Importing does not call a provider, dispatch delivery or apply effects.

Reconciliation rule: An import preparation descriptor preserves schema, mapping edition and source inventory separately from accepted or applied owner results. Exact direct child contracts: `mapping_binding.rs`, `schema_binding.rs`, `source_inventory.rs`.

# Integration

```text
authorized source documents and mapping edition
   ↓
import / preparation module surface
   ↓
typed import staging and business-owner intake
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible import / preparation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnknownMapping`, `InvalidUnit`, `RequiredFieldMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_row_id`, `mapping_revision`, `original_value`, `unit_code`, `row_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A prepared mapping M1 names source inventory I1 but no import outcome; retain mapping and inventory, no acceptance inferred.

Apply [I02](../../../INTEGRATIONS-ACCEPTANCE-169.md#i02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
