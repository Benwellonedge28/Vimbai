<!-- Costing margin deterioration signal contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the margin deterioration signal contract for Costing `monitoring/signals`. Planned target `src/monitoring/signals/margin_deterioration_signal.rs` appears in the pinned master at source line 2376.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants; no external dispatch, physical control, or financial effect.

# Invariants

Report and control observations are derived snapshots. Separate provisional, missing, verified zero and final results. Report generation, delivery, reconciliation and accounting effect are independent states. Margin deterioration signal carries evidence for the comparison basis, exact amount/currency and sign convention. An undefined ratio is distinct from a verified zero.

# Integration

~~~text
pinned qualified cost and evidence snapshots
   ↓
Costing margin deterioration signal contract
   ↓
report readers and control owners
~~~

# Scalability

No semantic limit is imposed on legitimate margin deterioration signal inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`IncompleteSnapshot`, `ScopeMismatch`, `UnverifiedResult`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `SnapshotId`, `Watermark`, `Currency`, `Basis`, `KnownAmount`, `MissingCount`, `Completeness`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** Read a stable two-page snapshot while new costs arrive. Existing totals stay unchanged for that snapshot, later rows appear in a newer view; incomplete reads cannot claim completeness. Separate synthetic fixture: Compare an explicit exact zero margin deterioration signal from the pinned fixture with absent evidence for the same field. Preserve zero without coercing the absent field into a comparable numeric result.
