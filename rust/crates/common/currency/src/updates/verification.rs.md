# updates/verification.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Whether a file may take the place of the built-in list.

| Rule | Where it is tested |
| --- | --- |
| Changed after it was sealed: refused | `a_new_currency_and_a_better_name_are_taken` |
| Made for another version of the program: refused | `a_file_for_another_program_or_of_another_kind_is_refused` |
| A currency that is missing: refused | `known_money_cannot_be_divided_differently_or_be_lost` |
| Another number of decimal places, code or kind for a known currency: refused, also with a higher edition | same test |
| Anything else about a known currency needs a higher edition | same test |

A mistake in a file is told by name. The seal shows that a file was changed by accident; it is not a signature and does not say who made it.

<!-- Currency verification contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the verification contract for Currency `updates`. The planned target `src/updates/verification.rs` appears in the pinned master at source line 577.

# Does not own

This file does not own FX observations, cash custody, ledger posting, legal status determinations, or financial recognition decisions; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Currency changeover needs an approved ratio, date and scope. Keep original exact amounts in their original currency; a display name change is not a conversion. For verification, bound the updates record to its stable identifier, edition and explicit scope. Unknown and missing source data cannot become authoritative defaults.

# Integration

~~~text
versioned currency records and independently sourced changeover policy
   ↓
Currency verification contract
   ↓
migration and historical reporting
~~~

# Scalability

No semantic limit is imposed on eligible verification work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RatioMissing`, `CutoffMismatch`, `ChangeoverUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `target_id`, `ratio_ref`, `effective_at`, `mapping_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** An old currency and replacement share a name but no approved mapping. Keep original value legible and block conversion instead of assuming a 1:1 ratio. Verify the verification result tracks its own scoped evidence; an unavailable owner result stays unresolved.
