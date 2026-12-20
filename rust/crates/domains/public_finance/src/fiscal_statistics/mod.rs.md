<!-- Src Fiscal Statistics interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `accounting_bridge.rs`, `budget_bridge.rs`, `statistical_snapshot.rs`. The pinned owner design declares `src/fiscal_statistics/mod.rs` at line 2527.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Map scopes, exact currencies and institutional boundary explicitly. Statistical bridge or elimination is a report adjustment, not a source ledger mutation. Reconcile qualified originals and paired references, not totals alone; publish unresolved residual and basis. Expose these declared child interfaces: `accounting_bridge.rs`, `adjustments/`, `budget_bridge.rs`, `classification/`, `foundation/`, `institutional_sectors/`, `statements/`, `statistical_snapshot.rs`, `supplementary/`, `verification.rs`. Importing them does not grant fiscal authority or perform an effect. Verify the declared composition of these previously qualified child contracts: `accounting_bridge.rs`, `budget_bridge.rs`, `statistical_snapshot.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified Accounting, budget and statistical snapshots
   ↓
Src Fiscal Statistics interface composition
   ↓
reconciled fiscal views and reporting
~~~

# Scalability

No semantic limit is imposed on eligible fiscal statistics module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `MappingAmbiguous`, `PairMissing`, `CoverageUnverified`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `SnapshotId`, `MappingEdition`, `SourceKey`, `CounterpartyRef`, `Currency`, `CoverageStatus`, `OriginalAmount`, `BridgeAdjustment`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. Two snapshots total the same amount but a loan is tied to a wrong counterparty. Cutoff reconciliation and elimination are blocked for that item; neither source ledger changes. For this module, compare closure over `accounting_bridge.rs`, `budget_bridge.rs`, `statistical_snapshot.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
