# Ownership

This file owns the primitives / boolean module surface contract for Wire `primitives/boolean`. The planned target `src/primitives/boolean/mod.rs` appears in the [pinned master](../../../WIRE-DESIGN.md) at source line 599.

Exact planned placement: [pinned master](../../../WIRE-DESIGN.md) at source line 599; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own network routing, application authorization, execution, recognition, data source authority, cash movement or ledger posting.

# Invariants

Preserve schema version and semantic owner; encoding or decoding never grants permission or acknowledges owner effects. Unknown required editions fail explicitly. Expose only the mapped local interfaces: `representation.rs`. Importing starts neither processing nor financial effects.

Reconciliation rule: The boolean representation facade distinguishes true, false and absent optional boolean without converting absence into false. Direct child contracts: `representation.rs`.

# Integration

```text
approved contract and immutable source data
   ↓
primitives / boolean module surface
   ↓
Wire envelope and owning API adapter
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible primitives / boolean module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedEdition`, `InvalidEnvelope`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `schema_id`, `edition`, `scope_ref`, `operation_id`, `message_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Encode/decode three fictional variants true, false and absent according to fixture schema; verify each remains distinct.

Apply [W01](../../../WIRE-ACCEPTANCE-173.md#w01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
