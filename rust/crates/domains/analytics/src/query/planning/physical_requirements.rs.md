<!-- Analytics physical requirements contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the physical requirements contract for Analytics `query/planning`. Planned target `src/query/planning/physical_requirements.rs` appears in the pinned master at source line 867.

# Does not own

This file does not own authoritative data mutations, Accounting treatment, Ledger postings, payment or settlement, access grants, report issue state, or reusable mathematics owned by Common, Calculations, Statistics, Actuarial or Valuation; no external publication or dispatch, physical control, protected operation, or financial effect.

# Invariants

Validate authorized dimensions and push qualification before any paging, grouping or reduction. Cursor binds snapshot, query and scope. Stable order and exact partition merges cannot lose rows or execute arbitrary statements. Keep physical requirements attached to the exact qualified query / planning record. Preserve its declared source, time basis and whether it is observed, assumed, derived or unavailable.

# Integration

~~~text
structured authorized analytical request
   ↓
Analytics physical requirements contract
   ↓
scoped result or bounded continuation
~~~

# Scalability

No semantic limit is imposed on eligible physical requirements inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `UnsupportedPlan`, `CursorMismatch`, `BudgetExceeded`, `IncompleteResult`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `QueryId`, `SnapshotId`, `Scope`, `Predicate`, `Grain`, `PlanRevision`, `Cursor`, `Completeness`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** A fixture has 501 matching records with relevant records beyond a prior page boundary. Result returns exactly 501 over qualified pages; change filter and the existing cursor is invalid. Verify the physical requirements result tracks its own scoped evidence; an unavailable owner result stays unresolved.
