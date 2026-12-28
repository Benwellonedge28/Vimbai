# standards/iso_4217/parser.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Not built. The official list is not read, because permission for it is an open question for the owner. A change to the money of the world comes in as a file, see `updates/update_package.rs`.

<!-- Currency parser contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the parser contract for Currency `standards/iso_4217`. The planned target `src/standards/iso_4217/parser.rs` appears in the pinned master at source line 282.

# Does not own

This file does not own FX observations, cash custody, ledger posting, legal status determinations, or financial recognition decisions; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

A code match does not prove identity, tender status or availability. Preserve explicitly qualified custom currency codes; do not infer official classification or authority. For parser, bound the standards / iso 4217 record to its stable identifier, edition and explicit scope. Unknown and missing source data cannot become authoritative defaults.

# Integration

~~~text
reviewed monetary identity and source edition
   ↓
Currency parser contract
   ↓
Common currency qualification and reference lookup
~~~

# Scalability

No semantic limit is imposed on eligible parser work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CurrencyUnknown`, `IssuerUnverified`, `CodeAmbiguous`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `currency_id`, `code_namespace`, `issuer_ref`, `edition`, `effective_interval`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A local token and a fiat code share a display label. They cannot be summed or converted by alias, and no official tender status is inferred. Verify the parser result tracks its own scoped evidence; an unavailable owner result stays unresolved.
