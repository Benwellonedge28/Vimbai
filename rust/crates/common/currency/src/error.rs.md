# error.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The failures of this crate, each with a fixed code for other programs. An unknown currency, an unknown number of decimal places and a code for something other than money are three different errors.

| Rule | Where it is tested |
| --- | --- |
| An unknown currency is an error and never has two decimal places | `each_currency_has_its_own_places_and_an_unknown_one_has_none` in `registry/lookup.rs` |
| A note or coin that is not valid has its own code, `currency.invalid_denomination` | `a_note_worth_nothing_or_told_twice_is_refused` in `registry/builder.rs` |
| `currency.invalid_update` says why a newer list cannot be used | `a_file_for_another_program_or_of_another_kind_is_refused` in `updates/verification.rs` |

# Ownership

This file owns the error contract for Currency `src`. The planned target `src/error.rs` appears in the [pinned master](../CURRENCY-DESIGN.md) at pinned source line 245.

# Does not own

This file does not own FX observations, cash custody, ledger posting, legal status determinations, or financial recognition decisions.

# Invariants

A code match does not prove identity, tender status or availability. Preserve explicitly qualified custom currency codes; do not infer official classification or authority. For error, bound the src record to its stable identifier, edition and explicit scope. Unknown and missing source data cannot become authoritative defaults.

Monetary identity failures distinguish unresolved candidate, ambiguous alias and unavailable approved mapping.

# Integration

```text
reviewed monetary identity and source edition
   ↓
error
   ↓
Common currency qualification and reference lookup
```

Preserve original scoped source and exact evidence; identified, sourced, mapped, approved, and independently qualified are distinct.

# Scalability

No semantic limit is imposed on eligible error work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CurrencyUnknown`, `IssuerUnverified`, `CodeAmbiguous`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `currency_id`, `code_namespace`, `issuer_ref`, `edition`, `effective_interval`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Compare a missing label, duplicate fixture alias and a known obsolete code without mapping. Expect three distinct error outcomes and no value conversion.

Shared acceptance context: Apply [C01](../CURRENCY-ACCEPTANCE-172.md#c01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
