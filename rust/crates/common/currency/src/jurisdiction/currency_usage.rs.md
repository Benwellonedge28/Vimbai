# jurisdiction/currency_usage.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

What a currency is in a place, for how long, and which source says so. The roles: the place's own money (`official`), shared in a union (`union`), the money of the state a territory belongs to (`territorial`), another state's money taken as the official one (`foreign_official`), and another money the law accepts beside the official one (`legal_tender`).

| Rule | Where it is tested |
| --- | --- |
| A currency can be legal tender in a place without being its official money | `the_rand_is_money_in_its_neighbours_beside_their_own` in `usage_history.rs` |

This is not legal advice. What is not recorded is not stated.

<!-- Currency currency usage contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the currency usage contract for Currency `jurisdiction`. The planned target `src/jurisdiction/currency_usage.rs` appears in the pinned master at source line 425.

# Does not own

This file does not own FX observations, cash custody, ledger posting, legal status determinations, or financial recognition decisions; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

A code match does not prove identity, tender status or availability. Preserve explicitly qualified custom currency codes; do not infer official classification or authority. For currency usage, carry declared exact value, typed units, effective basis and source reference. A missing rate, unsupported precision or display rounding cannot become a canonical amount.

# Integration

~~~text
reviewed monetary identity and source edition
   ↓
Currency currency usage contract
   ↓
Common currency qualification and reference lookup
~~~

# Scalability

No semantic limit is imposed on eligible currency usage work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CurrencyUnknown`, `IssuerUnverified`, `CodeAmbiguous`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `currency_id`, `code_namespace`, `issuer_ref`, `edition`, `effective_interval`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A local token and a fiat code share a display label. They cannot be summed or converted by alias, and no official tender status is inferred. Verify the currency usage result tracks its own scoped evidence; an unavailable owner result stays unresolved.
