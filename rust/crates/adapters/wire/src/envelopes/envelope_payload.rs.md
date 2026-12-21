# Ownership

This file owns the envelope payload contract for Wire `envelopes`. The planned target `src/envelopes/envelope_payload.rs` appears in the [pinned master](../../WIRE-DESIGN.md) at source line 1434.

Exact planned placement: [pinned master](../../WIRE-DESIGN.md) at source line 1434; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own network routing, application authorization, execution, recognition, data source authority, cash movement or ledger posting.

# Invariants

Preserve schema version and semantic owner; encoding or decoding never grants permission or acknowledges owner effects. Unknown required editions fail explicitly. For envelope payload, bind the envelopes record to approved scope, version and original evidence. A typed attachment or request is data, never an authorization or command.

Reconciliation rule: An envelope payload retains declared record type and source edition separately from envelope metadata and processing status.

# Integration

```text
approved contract and immutable source data
   ↓
envelope payload
   ↓
Wire envelope and owning API adapter
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible envelope payload work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedEdition`, `InvalidEnvelope`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `schema_id`, `edition`, `scope_ref`, `operation_id`, `message_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Roundtrip fictional document D1 in envelope E1 with result unknown; preserve both IDs and unresolved status.

Apply [W01](../../WIRE-ACCEPTANCE-173.md#w01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
