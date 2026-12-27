# standards/iso_4217/withdrawn.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Seven currencies that ended, with their dates, and six legal changes: Zimbabwe 2006, 2008, 2009 and 2024, Curaçao and Sint Maarten 2025, Bulgaria 2026. It is not complete.

| Rule | Where it is tested |
| --- | --- |
| The lev and the euro were both money in January 2026 | `the_lev_became_the_euro_and_both_were_money_for_a_month` |
| Zimbabwe's money can be followed from change to change | `the_money_of_zimbabwe_is_followed_from_the_first_dollar_to_the_zig` in `historical/timeline.rs` |

<!-- Currency withdrawn contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the withdrawn contract for Currency `standards/iso_4217`. The planned target `src/standards/iso_4217/withdrawn.rs` appears in the pinned master at source line 278.

# Does not own

This file does not own FX observations, cash custody, ledger posting, legal status determinations, or financial recognition decisions; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

A code match does not prove identity, tender status or availability. Preserve explicitly qualified custom currency codes; do not infer official classification or authority. For withdrawn, bound the standards / iso 4217 record to its stable identifier, edition and explicit scope. Unknown and missing source data cannot become authoritative defaults.

# Integration

~~~text
reviewed monetary identity and source edition
   ↓
Currency withdrawn contract
   ↓
Common currency qualification and reference lookup
~~~

# Scalability

No semantic limit is imposed on eligible withdrawn work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CurrencyUnknown`, `IssuerUnverified`, `CodeAmbiguous`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `currency_id`, `code_namespace`, `issuer_ref`, `edition`, `effective_interval`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A local token and a fiat code share a display label. They cannot be summed or converted by alias, and no official tender status is inferred. Verify the withdrawn result tracks its own scoped evidence; an unavailable owner result stays unresolved.
