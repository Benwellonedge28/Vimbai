# registry/lookup.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Looks a currency up by its code, with a day and a namespace when they are known. `money` is for documents: it also finds money that has ended, because old documents name it.

| Rule | Where it is tested |
| --- | --- |
| Each currency has its own places and an unknown one is an error | `each_currency_has_its_own_places_and_an_unknown_one_has_none` |
| A code used twice means the money of its day | `a_code_used_twice_means_the_money_of_its_day` |
| An own currency called USD does not become the dollar | `an_own_money_named_usd_does_not_become_the_dollar` |

<!-- Currency lookup contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the lookup contract for Currency `registry`. The planned target `src/registry/lookup.rs` appears in the pinned master at source line 302.

# Does not own

This file does not own FX observations, cash custody, ledger posting, legal status determinations, or financial recognition decisions; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

A code match does not prove identity, tender status or availability. Preserve explicitly qualified custom currency codes; do not infer official classification or authority. For lookup, bound the registry record to its stable identifier, edition and explicit scope. Unknown and missing source data cannot become authoritative defaults.

# Integration

~~~text
reviewed monetary identity and source edition
   ↓
Currency lookup contract
   ↓
Common currency qualification and reference lookup
~~~

# Scalability

No semantic limit is imposed on eligible lookup work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CurrencyUnknown`, `IssuerUnverified`, `CodeAmbiguous`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `currency_id`, `code_namespace`, `issuer_ref`, `edition`, `effective_interval`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A local token and a fiat code share a display label. They cannot be summed or converted by alias, and no official tender status is inferred. Verify the lookup result tracks its own scoped evidence; an unavailable owner result stays unresolved.
