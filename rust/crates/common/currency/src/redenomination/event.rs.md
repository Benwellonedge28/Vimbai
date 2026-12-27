# redenomination/event.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

A dated legal change from one currency to another, with its source. It is not an exchange rate and changes no entry that was written before.

| Rule | Where it is tested |
| --- | --- |
| One currency is changed into another once | `a_change_to_a_currency_nobody_defined_is_refused` in `registry/builder.rs` |

The time both could be used is in the periods of the two currencies. Where and until when old notes can be handed in is not built.

<!-- Currency event contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the event contract for Currency `redenomination`. The planned target `src/redenomination/event.rs` appears in the pinned master at source line 412.

# Does not own

This file does not own FX observations, cash custody, ledger posting, legal status determinations, or financial recognition decisions; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Currency changeover needs an approved ratio, date and scope. Keep original exact amounts in their original currency; a display name change is not a conversion. For event, bound the redenomination record to its stable identifier, edition and explicit scope. Unknown and missing source data cannot become authoritative defaults.

# Integration

~~~text
versioned currency records and independently sourced changeover policy
   ↓
Currency event contract
   ↓
migration and historical reporting
~~~

# Scalability

No semantic limit is imposed on eligible event work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RatioMissing`, `CutoffMismatch`, `ChangeoverUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `target_id`, `ratio_ref`, `effective_at`, `mapping_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** An old currency and replacement share a name but no approved mapping. Keep original value legible and block conversion instead of assuming a 1:1 ratio. Verify the event result tracks its own scoped evidence; an unavailable owner result stays unresolved.
