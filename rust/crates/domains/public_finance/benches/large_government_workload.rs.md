# Ownership

This file owns the large government workload contract for Public Finance `benches`. Planned target `benches/large_government_workload.rs` appears in the [pinned master](../PUBLIC-FINANCE-DESIGN.md) at pinned source line 4226. No Rust crate exists here at this pin.

# Does not own

This file does not own Budgeting consumption, Accounting recognition, Ledger posting, Treasury cash execution, legal determinations, access grants, or changes to source-owned records. It does not move money.

# Invariants

Run bounded repeatable workloads with exact outputs and scope coverage. Performance is not legal authorization or production verification. Benchmark large government workload on inert fixtures with an explicit size, budget and retained output coverage; distinguish full from cancelled or withheld results.

A financial workload benchmark must compare exact qualified output to a reference and keep scarce-resource or partial runs separate.

# Integration

```text
synthetic approved scoped workloads
   ↓
large government workload
   ↓
performance qualification
```

Check current eligibility and qualified owner records, then record references and evidence status. A consultation result, report, analytical estimate or command acknowledgement confers no financial effect.

# Scalability

No semantic limit is imposed on eligible large government workload inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `FixtureInvalid`, `CoverageIncomplete`, `BudgetExceeded`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `FixtureId`, `SnapshotId`, `Scope`, `Operations`, `ResultCount`, `Budget`, `PeakMemory`, `RunState`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Run a synthetic dataset containing 8 funds and 5000 approved expense summaries including zero entries. Compare output identity/count and exact totals to a known reference; change coverage and withhold qualified measurements rather than accepting a faster subset.

Original acceptance context: Apply [W](../PUBLIC-FINANCE-ACCEPTANCE-152.md#w) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.
