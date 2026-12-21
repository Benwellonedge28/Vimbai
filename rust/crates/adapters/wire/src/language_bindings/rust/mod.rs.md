# Ownership

This file owns the language bindings / rust module surface contract for Wire `language_bindings/rust`. The planned target `src/language_bindings/rust/mod.rs` appears in the [pinned master](../../../WIRE-DESIGN.md) at source line 2430.

Exact planned placement: [pinned master](../../../WIRE-DESIGN.md) at source line 2430; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own network routing, application authorization, execution, recognition, data source authority, cash movement or ledger posting.

# Invariants

No arbitrary commands, movements, external calls or permission changes arise from a DTO. Transport receipt remains separate from receiver processing or business effects. Expose only the mapped local interfaces: `native_type_binding.rs`. Importing starts neither processing nor financial effects.

Reconciliation rule: The native Rust representation facade exposes mapped local type bindings, preserving type distinctions rather than silently converting empty, missing and zero. Direct child contracts: `native_type_binding.rs`.

# Integration

```text
versioned owner facts and isolated fixture inputs
   ↓
language bindings / rust module surface
   ↓
registered interoperable and scoped consumers
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible language bindings / rust module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DestinationUnqualified`, `RecipientRevoked`, `ReceiverUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `schema_edition`, `subscription_ref`, `fixture_ref`, `correlation_id`, `owner_outcome_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Roundtrip fictional Rust record with false boolean, integer zero and absent optional field; verify all three distinct representations.

Apply [W06](../../../WIRE-ACCEPTANCE-173.md#w06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
