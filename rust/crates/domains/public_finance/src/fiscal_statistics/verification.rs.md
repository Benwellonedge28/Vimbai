# Ownership

This file owns the verification contract for Public Finance `fiscal_statistics`. Planned target `src/fiscal_statistics/verification.rs` appears in the [pinned master](../../PUBLIC-FINANCE-DESIGN.md) at pinned source line 2567. No Rust crate exists here at this pin.

# Does not own

This file does not own Budgeting consumption, Accounting recognition, Ledger posting, Treasury cash execution, legal determinations, access grants, or changes to source-owned records. It does not move money.

# Invariants

Map scopes, exact currencies and institutional boundary explicitly. Statistical bridge or elimination is a report adjustment, not a source ledger mutation. Reconcile qualified originals and paired references, not totals alone; publish unresolved residual and basis. Verification binds exact original identity, qualified issuer, source decision and revision; conflicting or incomplete evidence remains separately visible.

Statistics require explicit population, inclusion rule, period, and complete owner coverage. A plausible aggregate is not proof the expected source units were included.

# Integration

```text
qualified Accounting, budget and statistical snapshots
   ↓
verification
   ↓
reconciled fiscal views and reporting
```

Check current eligibility and qualified owner records, then record references and evidence status. A consultation result, report, analytical estimate or command acknowledgement confers no financial effect.

# Scalability

No semantic limit is imposed on eligible verification inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `MappingAmbiguous`, `PairMissing`, `CoverageUnverified`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `SnapshotId`, `MappingEdition`, `SourceKey`, `CounterpartyRef`, `Currency`, `CoverageStatus`, `OriginalAmount`, `BridgeAdjustment`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): For an expected sample of 3 units, report synthetic USD30 from two observed units as partial. Add an independently scoped third observed zero and require completion with the same USD30 but distinct evidence.

Original acceptance context: Apply [K](../../PUBLIC-FINANCE-ACCEPTANCE-152.md#k) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.
