# Ownership

This file owns the correlation contract for Integrations `exchange/bidirectional`. The planned target `src/exchange/bidirectional/correlation.rs` appears in the [pinned master](../../../INTEGRATIONS-DESIGN.md) at source line 1220.

Exact planned placement: [pinned master](../../../INTEGRATIONS-DESIGN.md) at source line 1220; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines.

# Invariants

Round-trip raw provenance and qualification. Never silently substitute exchange rates, dates or unknown classifications; a mapped row is not a booked transaction. For correlation, record the exchange / bidirectional fact with effective scope and source edition. A request or transport result cannot advance independent business state.

Reconciliation rule: Inbound and outbound historical observation references remain separate even when associated with the same exchange correlation; occurrence order is not a settlement claim.

# Integration

```text
authorized source documents and mapping edition
   ↓
correlation
   ↓
typed import staging and business-owner intake
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible correlation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnknownMapping`, `InvalidUnit`, `RequiredFieldMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_row_id`, `mapping_revision`, `original_value`, `unit_code`, `row_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Synthetic exchange E has outbound O and inbound I with matching correlation but no business-owner receipt; history lists both references and outcome remains unverified.

Apply [I02](../../../INTEGRATIONS-ACCEPTANCE-169.md#i02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
