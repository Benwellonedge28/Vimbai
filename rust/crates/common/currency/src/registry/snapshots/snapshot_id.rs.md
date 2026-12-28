# registry/snapshots/snapshot_id.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

A SHA-256 digest of everything a register holds.

| Rule | Where it is tested |
| --- | --- |
| The same content gives the same identity, and any difference another | `the_order_of_adding_does_not_change_the_register` in `registry/builder.rs` |
| Uses, unions and issuers are part of the identity of a register | `a_use_told_twice_or_of_an_unknown_currency_is_refused` in `registry/builder.rs` |
| Notes, coins, cash steps, exchange terms, signs, names and digital forms are part of the identity of a register | No test of its own yet |

<!-- Currency snapshot id contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the snapshot id contract for Currency `registry/snapshots`. The planned target `src/registry/snapshots/snapshot_id.rs` appears in the pinned master at source line 317.

# Does not own

This file does not own FX observations, cash custody, ledger posting, legal status determinations, or financial recognition decisions; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

A code match does not prove identity, tender status or availability. Preserve explicitly qualified custom currency codes; do not infer official classification or authority. For snapshot id, bound the registry / snapshots record to its stable identifier, edition and explicit scope. Unknown and missing source data cannot become authoritative defaults.

# Integration

~~~text
reviewed monetary identity and source edition
   ↓
Currency snapshot id contract
   ↓
Common currency qualification and reference lookup
~~~

# Scalability

No semantic limit is imposed on eligible snapshot id work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CurrencyUnknown`, `IssuerUnverified`, `CodeAmbiguous`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `currency_id`, `code_namespace`, `issuer_ref`, `edition`, `effective_interval`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A local token and a fiat code share a display label. They cannot be summed or converted by alias, and no official tender status is inferred. Verify the snapshot id result tracks its own scoped evidence; an unavailable owner result stays unresolved.
