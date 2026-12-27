# lifecycle/status.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

How a currency stands on a day: not yet introduced, in use, being replaced, ended, redeemable.

| Rule | Where it is tested |
| --- | --- |
| Several may hold at once, as for the lev in January 2026 | `several_things_hold_at_once` |

Whether it is legal tender is a different question; `jurisdiction/currency_usage.rs` answers it for each place.

<!-- Currency status contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the status contract for Currency `lifecycle`. The planned target `src/lifecycle/status.rs` appears in the pinned master at source line 383.

# Does not own

This file does not own FX observations, cash custody, ledger posting, legal status determinations, or financial recognition decisions; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Currency changeover needs an approved ratio, date and scope. Keep original exact amounts in their original currency; a display name change is not a conversion. For status, bound the lifecycle record to its stable identifier, edition and explicit scope. Unknown and missing source data cannot become authoritative defaults.

# Integration

~~~text
versioned currency records and independently sourced changeover policy
   ↓
Currency status contract
   ↓
migration and historical reporting
~~~

# Scalability

No semantic limit is imposed on eligible status work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RatioMissing`, `CutoffMismatch`, `ChangeoverUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `target_id`, `ratio_ref`, `effective_at`, `mapping_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** An old currency and replacement share a name but no approved mapping. Keep original value legible and block conversion instead of assuming a 1:1 ratio. Verify the status result tracks its own scoped evidence; an unavailable owner result stays unresolved.
