# Ownership

This file owns the file source contract for Integrations `file_exchange`. The planned target `src/file_exchange/file_source.rs` appears in the [pinned master](../../INTEGRATIONS-DESIGN.md) at source line 1526.

Exact planned location: [pinned master](../../INTEGRATIONS-DESIGN.md) line 1526; design only, not implementation or execution evidence.

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines.

# Invariants

Round-trip raw provenance and qualification. Never silently substitute exchange rates, dates or unknown classifications; a mapped row is not a booked transaction. For file source, record the file exchange fact with effective scope and source edition. A request or transport result cannot advance independent business state.

Reconciliation rule: An import source descriptor preserves opaque source identity and recorded revision distinct from interpreted business records.

# Integration

```text
authorized source documents and mapping edition
   ↓
file source
   ↓
typed import staging and business-owner intake
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible file source work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnknownMapping`, `InvalidUnit`, `RequiredFieldMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_row_id`, `mapping_revision`, `original_value`, `unit_code`, `row_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Synthetic files F1 and F2 share display name but distinct source IDs and versions; preserve both as separate provenance references.

Apply [I02](../../INTEGRATIONS-ACCEPTANCE-169.md#i02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
