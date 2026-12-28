## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The crate root. Classification holds schemes, their editions, categories, the links between categories, the places of subjects in categories and the plans that add them up. It has no floating point, no clock, no thread and no network; the caller gives the day and a `WorkBudget`.

# Ownership

This file owns the lib contract for Classification `src`. The planned target `src/lib.rs` appears in the [pinned master](../CLASSIFICATION-DESIGN.md) at source line 383.

Exact planned placement: [pinned master](../CLASSIFICATION-DESIGN.md) at source line 383; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own accounting chart rules, authorizations, jurisdiction policy, commodity ownership or source dataset publication.

# Invariants

Both scheme and edition are part of canonical classification; aliases cannot overwrite stable identity. Declare explicitly when a concept is ambiguous or unknown. For lib, bound the src record to its stable identifier, edition and explicit scope. Unknown and missing source data cannot become authoritative defaults.

Reconciliation rule: Classification facade preserves scheme ID, source edition and qualification observations independently from display labels. Named direct root contracts: `aggregation/mod.rs`, `assignments/mod.rs`, `classification/mod.rs`, `codes/mod.rs`, `compatibility/mod.rs`, `concepts/mod.rs`, `crosswalks/mod.rs`, `custom/mod.rs`, `diagnostics/mod.rs`, `dimensions/mod.rs`, `discovery/mod.rs`, `error.rs`, `historical/mod.rs`, `identity/mod.rs`, `integrity/mod.rs`, `interoperability/mod.rs`, `lifecycle/mod.rs`, `localisation/mod.rs`, `mappings/mod.rs`, `national/mod.rs`, `provenance/mod.rs`, `registry/mod.rs`, `relationships/mod.rs`, `rules/mod.rs`, `schemes/mod.rs`, `search/mod.rs`, `standards/mod.rs`, `taxonomy/mod.rs`, `traversal/mod.rs`, `updates/mod.rs`, `validation/mod.rs`.

# Integration

```text
approved catalogue scheme and underlying semantic references
   ↓
lib
   ↓
classification lookup
```

Preserve original scoped source and exact evidence; identified, sourced, mapped, approved, and independently qualified are distinct.

# Scalability

No semantic limit is imposed on eligible lib work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SchemeUnknown`, `CodeAmbiguous`, `AliasConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scheme_id`, `code_id`, `edition_ref`, `namespace_id`, `alias_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two source classification records share label C but scheme IDs S1 and S2 differ; read view preserves both qualified references and their grades.

Apply [L01](../CLASSIFICATION-ACCEPTANCE-172.md#l01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
