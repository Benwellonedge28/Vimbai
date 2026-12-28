# compatibility/legacy_catalogue.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. The answer of `GET /currencies/catalogue` still has `count` and `currencies` with `code`, `name` and `decimal_places`; more fields were added. It is made in `rust/crates/domains/banking/src/currency.rs`.

<!-- Currency legacy catalogue contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the legacy catalogue contract for Currency `compatibility`. The planned target `src/compatibility/legacy_catalogue.rs` appears in the pinned master at source line 563.

# Does not own

This file does not own FX observations, cash custody, ledger posting, legal status determinations, or financial recognition decisions; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Currency changeover needs an approved ratio, date and scope. Keep original exact amounts in their original currency; a display name change is not a conversion. For legacy catalogue, bound the compatibility record to its stable identifier, edition and explicit scope. Unknown and missing source data cannot become authoritative defaults.

# Integration

~~~text
versioned currency records and independently sourced changeover policy
   ↓
Currency legacy catalogue contract
   ↓
migration and historical reporting
~~~

# Scalability

No semantic limit is imposed on eligible legacy catalogue work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RatioMissing`, `CutoffMismatch`, `ChangeoverUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `target_id`, `ratio_ref`, `effective_at`, `mapping_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** An old currency and replacement share a name but no approved mapping. Keep original value legible and block conversion instead of assuming a 1:1 ratio. Verify the legacy catalogue result tracks its own scoped evidence; an unavailable owner result stays unresolved.
