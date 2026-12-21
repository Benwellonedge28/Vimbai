<!-- Analytics working capital intensity contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the working capital intensity contract for Analytics `working_capital`. Planned target `src/working_capital/working_capital_intensity.rs` appears in the pinned master at source line 1428.

# Does not own

This file does not own authoritative data mutations, Accounting treatment, Ledger postings, payment or settlement, access grants, report issue state, or reusable mathematics owned by Common, Calculations, Statistics, Actuarial or Valuation; no external publication or dispatch, physical control, credit decision, or financial effect.

# Invariants

Require comparable eligible values and declared denominator basis. Distinguish cleared, pending, restricted, projected, applied and reconciled amounts. Cash availability analytics cannot authorize a transfer or replace treasury policy. Keep working capital intensity attached to the exact qualified working capital record. Preserve its declared source, time basis and whether it is observed, assumed, derived or unavailable.

# Integration

~~~text
qualified finance, cost, budget and domain evidence
   ↓
Analytics working capital intensity contract
   ↓
compare liquidity and performance without source writes
~~~

# Scalability

No semantic limit is imposed on eligible working capital intensity inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `AmountUnverified`, `UndefinedDenominator`, `IncompatibleBasis`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `SourceOwner`, `SourceRevision`, `Currency`, `MethodEdition`, `ExposureState`, `Amount`, `TimeBasis`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** A USD 100 invoice with verified but unapplied USD 30 collection remains USD 100 outstanding. Once application is qualified, report USD 70 outstanding at the new cutoff; do not double subtract on replay. Verify the working capital intensity result tracks its own scoped evidence; an unavailable owner result stays unresolved.
