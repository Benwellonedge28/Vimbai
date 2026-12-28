# identity/mod.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Declares the parts of a currency's identity. It holds no logic.

# Ownership

This file owns the identity module surface contract for Currency `identity`. The planned target `src/identity/mod.rs` appears in the [pinned master](../../CURRENCY-DESIGN.md) at source line 248.

Exact planned placement: [pinned master](../../CURRENCY-DESIGN.md) at source line 248; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own FX observations, cash custody, ledger posting, legal status determinations, or financial recognition decisions.

# Invariants

A code match does not prove identity, tender status or availability. Preserve explicitly qualified custom currency codes; do not infer official classification or authority. Expose only the applicable mapped interfaces: `alphabetic_code.rs`, `canonical_identity.rs`, `collision.rs`, `currency_id.rs`, `definition_id.rs`, `external_identifier.rs`, `identifier.rs`, `identity_resolution.rs`, `namespace.rs`, `numeric_code.rs`. Importing a module does not adopt a rule or change canonical records.

Reconciliation rule: Typed currency identity composition preserves qualified source identifiers rather than choosing a match by display symbol. Direct child contracts: `alphabetic_code.rs`, `canonical_identity.rs`, `collision.rs`, `currency_id.rs`, `definition_id.rs`, `external_identifier.rs`, `identifier.rs`, `identity_resolution.rs`, `namespace.rs`, `numeric_code.rs`.

# Integration

```text
reviewed monetary identity and source edition
   ↓
identity module surface
   ↓
Common currency qualification and reference lookup
```

Preserve original scoped source and exact evidence; identified, sourced, mapped, approved, and independently qualified are distinct.

# Scalability

No semantic limit is imposed on eligible identity module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CurrencyUnknown`, `IssuerUnverified`, `CodeAmbiguous`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `currency_id`, `code_namespace`, `issuer_ref`, `edition`, `effective_interval`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two currency records share label X but distinct scope and identity; lookup by identifier returns each independently.

Apply [C01](../../CURRENCY-ACCEPTANCE-172.md#c01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
