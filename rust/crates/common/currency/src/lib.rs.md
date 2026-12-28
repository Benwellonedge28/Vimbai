# lib.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The crate `vimbai_currency`. It says which currencies there are, how exact each is, when it was used and what replaced it. It holds no amounts or exchange rates and converts nothing.

Built so far: `error`, `identity`, `precision/minor_units`, `provenance/source_reference`, `classification`, `definition`, `redenomination`, `historical`, `registry` (building, looking up, snapshot identity), `discovery/search`, `custom/custom_definition` and `standards/iso_4217`. The other folders are not built; [CURRENCY-DESIGN.md](../CURRENCY-DESIGN.md) lists them at its end.

# Ownership

This file owns the lib contract for Currency `src`. The planned target `src/lib.rs` appears in the [pinned master](../CURRENCY-DESIGN.md) at source line 244.

Exact planned placement: [pinned master](../CURRENCY-DESIGN.md) at source line 244; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own FX observations, cash custody, ledger posting, legal status determinations, or financial recognition decisions.

# Invariants

A code match does not prove identity, tender status or availability. Preserve explicitly qualified custom currency codes; do not infer official classification or authority. For lib, bound the src record to its stable identifier, edition and explicit scope. Unknown and missing source data cannot become authoritative defaults.

Reconciliation rule: Currency catalogue facade preserves stable source currency identifiers, display aliases and observed source qualification separately. Named direct root contracts: `classification/mod.rs`, `community/mod.rs`, `compatibility/mod.rs`, `custom/mod.rs`, `definition/mod.rs`, `denomination/mod.rs`, `diagnostics/mod.rs`, `digital/mod.rs`, `discovery/mod.rs`, `error.rs`, `historical/mod.rs`, `identity/mod.rs`, `integrity/mod.rs`, `interoperability/mod.rs`, `issuing_authorities/mod.rs`, `jurisdiction/mod.rs`, `lifecycle/mod.rs`, `localisation/mod.rs`, `monetary_unions/mod.rs`, `precision/mod.rs`, `provenance/mod.rs`, `redenomination/mod.rs`, `registry/mod.rs`, `standards/mod.rs`, `updates/mod.rs`, `validation/mod.rs`.

# Integration

```text
reviewed monetary identity and source edition
   ↓
lib
   ↓
Common currency qualification and reference lookup
```

Preserve original scoped source and exact evidence; identified, sourced, mapped, approved, and independently qualified are distinct.

# Scalability

No semantic limit is imposed on eligible lib work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CurrencyUnknown`, `IssuerUnverified`, `CodeAmbiguous`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `currency_id`, `code_namespace`, `issuer_ref`, `edition`, `effective_interval`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two differently qualified source records share symbol X; return both exact identity references without inferring interchangeability.

Apply [C01](../CURRENCY-ACCEPTANCE-172.md#c01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
