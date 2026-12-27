# issuing_authorities/multiple_issuers.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

All the issuers of a currency.

| Rule | Where it is tested |
| --- | --- |
| There may be several. None on record is an empty list, and does not mean that nobody issues it | `a_currency_may_have_several_issuers_or_none_on_record` |

<!-- Multiple issuers scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the multiple issuers contract for Currency `issuing_authorities`. The pinned owner design declares `src/issuing_authorities/multiple_issuers.rs` at line 450.

# Does not own

This file does not own legal interpretation, live provider effects, investment or settlement decisions, or downstream authoritative posting.

# Invariants

A code match does not prove identity, tender status or availability. Preserve explicitly qualified custom currency codes; do not infer official classification or authority. For multiple issuers, bound the issuing authorities record to its stable identifier, edition and explicit scope. Unknown and missing source data cannot become authoritative defaults.

# Integration

~~~text
reviewed monetary identity and source edition
   ↓
Multiple issuers scoped evidence
   ↓
Common currency qualification and reference lookup
~~~

# Scalability

No semantic limit is imposed on eligible multiple issuers work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CurrencyUnknown`, `IssuerUnverified`, `CodeAmbiguous`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `currency_id`, `code_namespace`, `issuer_ref`, `edition`, `effective_interval`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Record two issuers for the exact same currency and overlapping effective interval. Do not select one by list order or treat the other as duplicate based on display name.
