# registry/registry.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The register: read-only, and shared by all who read it. `bundled` is the one that comes with the program and needs no network.

| Rule | Where it is tested |
| --- | --- |
| Adding to a register makes another and leaves the first as it was | `an_own_money_named_usd_does_not_become_the_dollar` in `registry/lookup.rs` |
| Nothing the older table in Common held is missing or has other decimal places | `no_currency_vimbai_knew_is_lost_and_none_changed_its_places` in `standards/iso_4217/active.rs` |

<!-- Currency registry contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the registry contract for Currency `registry`. The planned target `src/registry/registry.rs` appears in the pinned master at source line 297.

# Does not own

This file does not own FX observations, cash custody, ledger posting, legal status determinations, or financial recognition decisions; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

A code match does not prove identity, tender status or availability. Preserve explicitly qualified custom currency codes; do not infer official classification or authority. For registry, bound the registry record to its stable identifier, edition and explicit scope. Unknown and missing source data cannot become authoritative defaults.

# Integration

~~~text
reviewed monetary identity and source edition
   ↓
Currency registry contract
   ↓
Common currency qualification and reference lookup
~~~

# Scalability

No semantic limit is imposed on eligible registry work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CurrencyUnknown`, `IssuerUnverified`, `CodeAmbiguous`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `currency_id`, `code_namespace`, `issuer_ref`, `edition`, `effective_interval`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A local token and a fiat code share a display label. They cannot be summed or converted by alias, and no official tender status is inferred. Verify the registry result tracks its own scoped evidence; an unavailable owner result stays unresolved.
