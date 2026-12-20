<!-- Public_Finance functional expenditure statistics contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the functional expenditure statistics contract for Public Finance `fiscal_statistics/supplementary`. Planned target `src/fiscal_statistics/supplementary/functional_expenditure_statistics.rs` appears in the pinned master at source line 2556. No Rust crate exists here at this pin.

# Does not own

This file does not own Budgeting consumption, Accounting recognition, Ledger posting, Treasury cash execution, legal determinations, access grants, or changes to source-owned records. It does not move money; no external dispatch, physical control, or financial effect.

# Invariants

Map scopes, exact currencies and institutional boundary explicitly. Statistical bridge or elimination is a report adjustment, not a source ledger mutation. Reconcile qualified originals and paired references, not totals alone; publish unresolved residual and basis. Attach functional expenditure statistics to the qualified fiscal statistics / supplementary record and keep its issuer, authority context and evidentiary status explicit.

# Integration

~~~text
qualified Accounting, budget and statistical snapshots
   ↓
Public_Finance functional expenditure statistics contract
   ↓
reconciled fiscal views and reporting
~~~

# Scalability

No semantic limit is imposed on eligible functional expenditure statistics inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `MappingAmbiguous`, `PairMissing`, `CoverageUnverified`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `SnapshotId`, `MappingEdition`, `SourceKey`, `CounterpartyRef`, `Currency`, `CoverageStatus`, `OriginalAmount`, `BridgeAdjustment`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** Two snapshots total the same amount but a loan is tied to a wrong counterparty. Cutoff reconciliation and elimination are blocked for that item; neither source ledger changes. Separate synthetic fixture: Fictional internal ledger-and-evidence records only, with no release or execution: Keep the numeric values equal but substitute the scoped functional expenditure statistics evidence from another Book or owner revision. The result remains unqualified; neither source record is rewritten.
