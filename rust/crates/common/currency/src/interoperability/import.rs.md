# interoperability/import.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Reads a written register. It goes through the same checks as the one that comes with the program.

| Rule | Where it is tested |
| --- | --- |
| Written and read again it is the same register | `a_register_written_and_read_again_is_the_same_register` in `interoperability/import.rs` |
| A word, figure or day that cannot be read is refused | `what_is_not_understood_is_refused` in `interoperability/import.rs` |

<!-- Currency import contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the import contract for Currency `interoperability`. The planned target `src/interoperability/import.rs` appears in the pinned master at source line 554.

# Does not own

This file does not own FX observations, cash custody, ledger posting, legal status determinations, or financial recognition decisions; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Currency changeover needs an approved ratio, date and scope. Keep original exact amounts in their original currency; a display name change is not a conversion. For import, bound the interoperability record to its stable identifier, edition and explicit scope. Unknown and missing source data cannot become authoritative defaults.

# Integration

~~~text
versioned currency records and independently sourced changeover policy
   ↓
Currency import contract
   ↓
migration and historical reporting
~~~

# Scalability

No semantic limit is imposed on eligible import work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RatioMissing`, `CutoffMismatch`, `ChangeoverUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `target_id`, `ratio_ref`, `effective_at`, `mapping_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** An old currency and replacement share a name but no approved mapping. Keep original value legible and block conversion instead of assuming a 1:1 ratio. Verify the import result tracks its own scoped evidence; an unavailable owner result stays unresolved.
