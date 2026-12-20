<!-- Execution Result typed evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the execution result contract for Analytics `execution`. Planned target `src/execution/execution_result.rs` appears in the [pinned master](../../ANALYTICS-DESIGN.md) at source line 3001. The pinned owner design declares `src/execution/execution_result.rs` at line 3001.

# Does not own

This file does not own authoritative data mutations, Accounting treatment, Ledger postings, payment or settlement, access grants, report issue state, or reusable mathematics owned by Common, Calculations, Statistics, Actuarial or Valuation.

# Invariants

Validate authorized dimensions and push qualification before any paging, grouping or reduction. Cursor binds snapshot, query and scope. Stable order and exact partition merges cannot lose rows or execute arbitrary statements. For execution result, return the issue, impacted scope and deterministic completeness state. An empty collection does not prove execution.

# Integration

~~~text
structured authorized analytical request
   ↓
Execution Result typed evidence
   ↓
scoped result or bounded continuation
~~~

# Scalability

No semantic limit is imposed on eligible execution result inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `UnsupportedPlan`, `CursorMismatch`, `BudgetExceeded`, `IncompleteResult`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `QueryId`, `SnapshotId`, `Scope`, `Predicate`, `Grain`, `PlanRevision`, `Cursor`, `Completeness`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** NotRun. A fixture has 501 matching records with relevant records beyond a prior page boundary. Result returns exactly 501 over qualified pages; change filter and the existing cursor is invalid. For this typed boundary: Use three eligible synthetic rows in two pages for `Scope` A. Query the second page using the original `Cursor`; with explicitly different scope B, return a typed mismatch with no rows. Use a local synthetic fixture; observe no source writes.
