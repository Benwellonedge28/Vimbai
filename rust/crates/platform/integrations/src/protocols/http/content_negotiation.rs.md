# Ownership

This file owns the content negotiation contract for Integrations `protocols/http`. The planned target `src/protocols/http/content_negotiation.rs` appears in the [pinned master](../../../INTEGRATIONS-DESIGN.md) at source line 821.

Exact planned placement: [pinned master](../../../INTEGRATIONS-DESIGN.md) at source line 821; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines.

# Invariants

Round-trip raw provenance and qualification. Never silently substitute exchange rates, dates or unknown classifications; a mapped row is not a booked transaction. For content negotiation, record the protocols / http fact with effective scope and source edition. A request or transport result cannot advance independent business state.

Reconciliation rule: Historical media type description preserves advertised alternatives and actual recorded representation separately; missing representation is not inferred from preference order.

# Integration

```text
authorized source documents and mapping edition
   ↓
content negotiation
   ↓
typed import staging and business-owner intake
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible content negotiation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnknownMapping`, `InvalidUnit`, `RequiredFieldMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_row_id`, `mapping_revision`, `original_value`, `unit_code`, `row_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Fixture offers CSV and JSON but observation has no representation entry; metadata displays two advertised types and unspecified observed type.

Apply [I02](../../../INTEGRATIONS-ACCEPTANCE-169.md#i02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
