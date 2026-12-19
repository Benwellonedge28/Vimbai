# Ownership

This file owns input admission and shared window semantics for [count](count_condition.rs.md), [sum](sum_condition.rs.md), [average](average_condition.rs.md) and [rate](rate_condition.rs.md). Proposed, not implemented. Target is listed at line 656 of the [pinned Alerts design](../../../ALERTS-DESIGN.md).

# Does not own

This file does not own metric meaning, exact numeric primitives, transport, notification, incident remediation, Accounting or ledger posting.

# Invariants

- Scope each evaluation to Book, metric, rule edition and immutable event-time window. Use a half-open interval [start, end) on a declared time basis. Ingestion time cannot substitute for event time.
- An observation owner supplies stable ID, revision, scope, event time and the source coverage frontier. Deduplicate exact repeated IDs/revisions. A conflicting same-ID revision blocks evaluation. Apply an explicit source supersession in a new evaluation edition; preserve prior evidence.
- A complete window requires a verified frontier for all selected source partitions and the entire interval. Unknown, incomplete and invalid input cannot produce a false threshold verdict, fabricated zero or evaluated-complete receipt.
- Keep metric result, comparator verdict, occurrence admission, cooldown and delivery separate. Re-evaluation of a corrected window uses the same logical occurrence key: update its evidence, do not re-emit an already admitted occurrence. An unrelated rule edition is not a retry.

# Integration

~~~text
Qualified observations + approved rule edition
   ↓
Shared aggregate snapshot and eligibility
   ↓
Typed condition comparator and occurrence owner
~~~

# Scalability

No semantic cap on observations or windows. Stream scoped pages and checkpoint against bounded budgets; unverified gaps leave the result incomplete.

# Determinism

Pin rule, comparator, window, source revision set, unit and frontier. Order by event time then stable scoped observation identity. Compare exact values before any display rounding.

# Resource safety

Use safe Rust, checked Common numeric/time types, bounded per-scope accumulation and cooperative cancellation. Resume from a qualified checkpoint without admitting duplicate occurrences.

# Errors

WindowInvalid, CoverageUnknown, ObservationConflict, ScopeMismatch, IncompatibleUnit, or BudgetExceeded. An error is not a comparator verdict.

# Serialization

Carry evaluation ID, logical occurrence key, rule ID/edition, Book, metric, window, typed unit, frontier, input revision references, coverage kind, optional exact result and explicit disposition. Preserve legacy response shapes.

# Testing

**NotRun.** Window [10:00, 10:10): duplicate ID counts once; event at exactly 10:10 is excluded; conflicting revision blocks; a missing page cannot become false or zero; a newer source correction updates evidence without duplicate alert admission.
