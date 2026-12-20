<!-- Public_Finance treasury reference reconciliation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the treasury reference reconciliation contract for Public Finance `fiscal_reconciliation`. Planned target `src/fiscal_reconciliation/treasury_reference_reconciliation.rs` appears in the pinned master at source line 2706. No Rust crate exists here at this pin.

# Does not own

This file does not own Budgeting consumption, Accounting recognition, Ledger posting, Treasury cash execution, legal determinations, access grants, or changes to source-owned records. It does not move money; no external dispatch, physical control, or financial effect.

# Invariants

Map scopes, exact currencies and institutional boundary explicitly. Statistical bridge or elimination is a report adjustment, not a source ledger mutation. Reconcile qualified originals and paired references, not totals alone; publish unresolved residual and basis. Treasury reference reconciliation binds exact original identity, qualified issuer, source decision and revision; conflicting or incomplete evidence remains separately visible.

# Integration

~~~text
qualified Accounting, budget and statistical snapshots
   ↓
Public_Finance treasury reference reconciliation contract
   ↓
reconciled fiscal views and reporting
~~~

# Scalability

No semantic limit is imposed on eligible treasury reference reconciliation inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `MappingAmbiguous`, `PairMissing`, `CoverageUnverified`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `SnapshotId`, `MappingEdition`, `SourceKey`, `CounterpartyRef`, `Currency`, `CoverageStatus`, `OriginalAmount`, `BridgeAdjustment`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** Two snapshots total the same amount but a loan is tied to a wrong counterparty. Cutoff reconciliation and elimination are blocked for that item; neither source ledger changes. Separate negative fixture: keep the other pinned inputs and the numeric value equal, but substitute the evidence record for treasury reference reconciliation from another Book or owner revision. The current treasury reference reconciliation evidence must not qualify, even with equal values; neither record is rewritten.
