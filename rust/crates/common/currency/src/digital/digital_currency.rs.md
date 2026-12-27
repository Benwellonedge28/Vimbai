# digital/digital_currency.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The kinds of digital money: the network's own, a token, a stablecoin, a wrapped currency. Its identity is made of the network and the contract, not of its code.

| Rule | Where it is tested |
| --- | --- |
| One code on two networks is two currencies | `one_code_on_two_networks_is_two_currencies` |
| None is ordinary money, and none stands for the dollar because it is called one | same test |

Whether it counts as cash or as a financial instrument is a question for the accounting standards, not for this file.

<!-- Currency digital currency contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the digital currency contract for Currency `digital`. The planned target `src/digital/digital_currency.rs` appears in the pinned master at source line 455.

# Does not own

This file does not own FX observations, cash custody, ledger posting, legal status determinations, or financial recognition decisions; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

A code match does not prove identity, tender status or availability. Preserve explicitly qualified custom currency codes; do not infer official classification or authority. For digital currency, carry declared exact value, typed units, effective basis and source reference. A missing rate, unsupported precision or display rounding cannot become a canonical amount.

# Integration

~~~text
reviewed monetary identity and source edition
   ↓
Currency digital currency contract
   ↓
Common currency qualification and reference lookup
~~~

# Scalability

No semantic limit is imposed on eligible digital currency work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CurrencyUnknown`, `IssuerUnverified`, `CodeAmbiguous`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `currency_id`, `code_namespace`, `issuer_ref`, `edition`, `effective_interval`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A local token and a fiat code share a display label. They cannot be summed or converted by alias, and no official tender status is inferred. Verify the digital currency result tracks its own scoped evidence; an unavailable owner result stays unresolved.
