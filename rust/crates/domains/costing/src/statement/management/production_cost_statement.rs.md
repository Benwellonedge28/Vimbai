<!-- Costing production cost statement contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the production cost statement contract for Costing `statement/management`. Planned target `src/statement/management/production_cost_statement.rs` appears in the pinned master at source line 2294.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants; no external dispatch, physical control, or financial effect.

# Invariants

Report and control observations are derived snapshots. Separate provisional, missing, verified zero and final results. Report generation, delivery, reconciliation and accounting effect are independent states. Carry production cost statement as a typed input or output of the declared statement / management contract; do not infer it from a shared label, zero or unrelated owner status.

# Integration

~~~text
pinned qualified cost and evidence snapshots
   ↓
Costing production cost statement contract
   ↓
report readers and control owners
~~~

# Scalability

No semantic limit is imposed on legitimate production cost statement inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`IncompleteSnapshot`, `ScopeMismatch`, `UnverifiedResult`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `SnapshotId`, `Watermark`, `Currency`, `Basis`, `KnownAmount`, `MissingCount`, `Completeness`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** Read a stable two-page snapshot while new costs arrive. Existing totals stay unchanged for that snapshot, later rows appear in a newer view; incomplete reads cannot claim completeness. Separate negative fixture: keep the other pinned inputs and the numeric value equal, but substitute the evidence record for production cost statement from another Book or owner revision. The current production cost statement evidence must not qualify, even with equal values; neither record is rewritten.
