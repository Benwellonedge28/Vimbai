# Ownership

This file owns the wire variant contract for Wire `model`. The planned target `src/model/wire_variant.rs` appears in the [pinned master](../../WIRE-DESIGN.md) at source line 560.

Exact planned placement: [pinned master](../../WIRE-DESIGN.md) at source line 560; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own network routing, application authorization, execution, recognition, data source authority, cash movement or ledger posting.

# Invariants

Preserve schema version and semantic owner; encoding or decoding never grants permission or acknowledges owner effects. Unknown required editions fail explicitly. For wire variant, bind the model record to approved scope, version and original evidence. A typed attachment or request is data, never an authorization or command.

Reconciliation rule: A wire variant record retains declared type discriminator and edition without guessing a replacement type for unknown labels.

# Integration

```text
approved contract and immutable source data
   ↓
wire variant
   ↓
Wire envelope and owning API adapter
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible wire variant work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedEdition`, `InvalidEnvelope`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `schema_id`, `edition`, `scope_ref`, `operation_id`, `message_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Read fictional variant X under schema 2; unsupported X remains explicit and must not default to another known variant.

Apply [W01](../../WIRE-ACCEPTANCE-173.md#w01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
