# registry/builder.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Puts a register together and refuses one that contradicts itself.

| Rule | Where it is tested |
| --- | --- |
| One identity cannot be defined twice | `one_identity_cannot_be_defined_twice` |
| A change names two currencies that are in the register | `a_change_to_a_currency_nobody_defined_is_refused` |
| The order of adding makes no difference | `the_order_of_adding_does_not_change_the_register` |
| A use told twice for one day, or of a currency nobody defined, is refused | `a_use_told_twice_or_of_an_unknown_currency_is_refused` |
| A note told twice or worth nothing, two cash steps at one place, and exchange terms that end before they begin are refused | `a_note_worth_nothing_or_told_twice_is_refused`, `a_place_has_one_cash_step_at_a_time` |
| One symbol for two currencies that are in use together, or two names in one language, is refused | `a_symbol_stands_for_one_currency_and_a_language_has_one_name` |

<!-- Currency builder contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the builder contract for Currency `registry`. The planned target `src/registry/builder.rs` appears in the pinned master at source line 299.

# Does not own

This file does not own FX observations, cash custody, ledger posting, legal status determinations, or financial recognition decisions; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

A code match does not prove identity, tender status or availability. Preserve explicitly qualified custom currency codes; do not infer official classification or authority. For builder, bound the registry record to its stable identifier, edition and explicit scope. Unknown and missing source data cannot become authoritative defaults.

# Integration

~~~text
reviewed monetary identity and source edition
   ↓
Currency builder contract
   ↓
Common currency qualification and reference lookup
~~~

# Scalability

No semantic limit is imposed on eligible builder work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CurrencyUnknown`, `IssuerUnverified`, `CodeAmbiguous`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `currency_id`, `code_namespace`, `issuer_ref`, `edition`, `effective_interval`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A local token and a fiat code share a display label. They cannot be summed or converted by alias, and no official tender status is inferred. Verify the builder result tracks its own scoped evidence; an unavailable owner result stays unresolved.
