<!-- Contracts document reference loading contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `performance_budget::document_reference_loading` boundary at planned path `src/performance_budget/document_reference_loading.rs`.

# Does not own

This file does not own database algorithms, identity, global Security policy, contract legal advice, payment transfer, Accounting recognition or Ledger posting; rely on competent source-owner interfaces; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Resolve only authorized necessary content lazily with explicit missing or withheld status. Operational budgets cannot convert incompleteness to a valid result or change semantic limits

# Integration

~~~text
Contracts work request and configured limits
   ↓
Contracts document reference loading contract
   ↓
Runtime admission and paged work consumer
~~~

# Scalability

No semantic limit is imposed on eligible contract records. Keep paged or streamed results under explicit batch admission with stable continuation and exact qualifying coverage

# Determinism

Pin authoritative scope, source cut, policy edition and ordering; use enforced committed revision followed by stable qualified ID as needed. Replays preserve intent and outcome rather than inferring from arrival order

# Resource safety

Use safe Rust. Release resource leases on cancellation and retain stable outcome lookup state. Materialize only approved fields and never hold a persistence transaction across external calls

# Errors

Expose typed WorkDeferred / ContinuationStale dispositions. Definite no-write, unavailable and unknown-effect outcomes need separate handling; do not log private payloads

# Serialization

Use explicit versioned form with `source_cut, admitted_budget, continuation, coverage`. Distinguish missing, withheld, invalid and numeric zero. Reject unknown state-changing semantics before mutation

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Page a pinned authorized projection with a resource budget of three rows; pause and resume without duplication. Reject changed visibility/source cut while retaining prior stable history and explicit completeness state. Exercise the archived document reference loading invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect
