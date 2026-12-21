<!-- Src Statement Accounting composition contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the declared module boundary and its named canonical children: `cost_of_sales_dataset.rs`, `financial_statement_reference.rs`, `inventory_cost_dataset.rs`, `trading_account_dataset.rs`. The pinned owner design declares `src/statement/accounting/mod.rs` at line 2302.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants.

# Invariants

Report and control observations are derived snapshots. Separate provisional, missing, verified zero and final results. Report generation, delivery, reconciliation and accounting effect are independent states. Declare only these mapped child interfaces: `cost_of_sales_dataset.rs`, `financial_statement_reference.rs`, `inventory_cost_dataset.rs`, `trading_account_dataset.rs`. Registration does not execute work. Preserve child authority for `cost_of_sales_dataset.rs`, `financial_statement_reference.rs`, `inventory_cost_dataset.rs`, `trading_account_dataset.rs`; declaring these interfaces does not accept a record or create an owner effect.

# Integration

~~~text
pinned qualified cost and evidence snapshots
   ↓
Src Statement Accounting composition contract
   ↓
report readers and control owners
~~~

# Scalability

No semantic limit is imposed on legitimate statement / accounting module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`IncompleteSnapshot`, `ScopeMismatch`, `UnverifiedResult`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `SnapshotId`, `Watermark`, `Currency`, `Basis`, `KnownAmount`, `MissingCount`, `Completeness`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** **NotRun.** Read a stable two-page snapshot while new costs arrive. Existing totals stay unchanged for that snapshot, later rows appear in a newer view; incomplete reads cannot claim completeness. Independently exercise the boundary with `cost_of_sales_dataset.rs`, `financial_statement_reference.rs`, `inventory_cost_dataset.rs`, `trading_account_dataset.rs`. Remove a prerequisite from the synthetic manifest: report incomplete data without substituting a different child result or creating a source effect.
