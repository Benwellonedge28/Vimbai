<!-- Analytics days payable outstanding contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the days payable outstanding contract for Analytics `payables`. Planned target `src/payables/days_payable_outstanding.rs` appears in the pinned master at source line 1501.

# Does not own

This file does not own authoritative data mutations, Accounting treatment, Ledger postings, payment or settlement, access grants, report issue state, or reusable mathematics owned by Common, Calculations, Statistics, Actuarial or Valuation; no publication, authority change, financial effect or mutation of owner records.

# Invariants

Require comparable eligible values and declared denominator basis. Distinguish cleared, pending, restricted, projected, applied and reconciled amounts. Cash availability analytics cannot authorize a transfer or replace treasury policy. Keep days payable outstanding attached to the exact qualified payables record. Preserve its declared source, time basis and whether it is observed, assumed, derived or unavailable

# Integration

~~~text
qualified finance, cost, budget and domain evidence
   ↓
Analytics days payable outstanding contract
   ↓
compare liquidity and performance without source writes
~~~

# Scalability

No semantic limit is imposed on eligible days payable outstanding inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write

# Errors

Return `AmountUnverified`, `UndefinedDenominator`, `IncompatibleBasis`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable

# Serialization

Version `SourceOwner`, `SourceRevision`, `Currency`, `MethodEdition`, `ExposureState`, `Amount`, `TimeBasis`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values

# Testing

**Proposed; NotRun.** Scenario anchor—not runtime evidence: A USD 100 invoice with verified but unapplied USD 30 collection remains USD 100 outstanding. Once application is qualified, report USD 70 outstanding at the new cutoff; do not double subtract on replay. Check the days payable outstanding boundary against the named owner proof.
