# updates/update_package.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The file with a newer list: its number, the day it was made, the program it was made for, its identity, and a whole register.

| Rule | Where it is tested |
| --- | --- |
| A file of another kind, cut short or larger than 16 megabytes is refused | `a_file_for_another_program_or_of_another_kind_is_refused` in `updates/verification.rs` |
| Only sealing writes a new identity into it | `a_new_currency_and_a_better_name_are_taken` in `updates/verification.rs` |

<!-- Currency update package contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the update package contract for Currency `updates`. The planned target `src/updates/update_package.rs` appears in the pinned master at source line 572.

# Does not own

This file does not own FX observations, cash custody, ledger posting, legal status determinations, or financial recognition decisions; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Currency changeover needs an approved ratio, date and scope. Keep original exact amounts in their original currency; a display name change is not a conversion. For update package, distinguish effective dates, publication time and knowledge cutoff. Preserve old records and link successor editions; never silently recompute a historic output.

# Integration

~~~text
versioned currency records and independently sourced changeover policy
   ↓
Currency update package contract
   ↓
migration and historical reporting
~~~

# Scalability

No semantic limit is imposed on eligible update package work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RatioMissing`, `CutoffMismatch`, `ChangeoverUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `target_id`, `ratio_ref`, `effective_at`, `mapping_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** An old currency and replacement share a name but no approved mapping. Keep original value legible and block conversion instead of assuming a 1:1 ratio. Verify the update package result tracks its own scoped evidence; an unavailable owner result stays unresolved.
