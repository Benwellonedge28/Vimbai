# Ownership

This file owns the exchange / bidirectional module surface contract for Integrations `exchange/bidirectional`. The planned target `src/exchange/bidirectional/mod.rs` appears in the [pinned master](../../../INTEGRATIONS-DESIGN.md) at source line 1218.

Exact planned placement: [pinned master](../../../INTEGRATIONS-DESIGN.md) at source line 1218; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines.

# Invariants

Round-trip raw provenance and qualification. Never silently substitute exchange rates, dates or unknown classifications; a mapped row is not a booked transaction. Expose the mapped local interfaces: `correlation.rs`, `exchange_plan.rs`, `reconciliation_binding.rs`. Importing does not call a provider, dispatch delivery or apply effects.

Reconciliation rule: Bidirectional exchange catalogue exposes correlation, plan and reconciliation-binding records without representing the association alone as confirmed reconciliation. Direct child contracts: `correlation.rs`, `exchange_plan.rs`, `reconciliation_binding.rs`.

# Integration

```text
authorized source documents and mapping edition
   ↓
exchange / bidirectional module surface
   ↓
typed import staging and business-owner intake
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible exchange / bidirectional module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnknownMapping`, `InvalidUnit`, `RequiredFieldMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_row_id`, `mapping_revision`, `original_value`, `unit_code`, `row_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Synthetic plan X links inbound and outbound correlation references but no independent reconciliation record; facade reports planned association and reconciliation unverified.

Apply [I02](../../../INTEGRATIONS-ACCEPTANCE-169.md#i02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
