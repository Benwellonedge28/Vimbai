# Ownership

This file owns the institutional population query contract for Public Finance `benches`. Planned target `benches/institutional_population_query.rs` appears in the [pinned master](../PUBLIC-FINANCE-DESIGN.md) at pinned source line 4221. No Rust crate exists here at this pin.

# Does not own

This file does not own Budgeting consumption, Accounting recognition, Ledger posting, Treasury cash execution, legal determinations, access grants, or changes to source-owned records. It does not move money.

# Invariants

Run bounded repeatable workloads with exact outputs and scope coverage. Performance is not legal authorization or production verification. Benchmark institutional population query on inert fixtures with an explicit size, budget and retained output coverage; distinguish full from cancelled or withheld results.

Time only a known, complete institution set identified by owner keys and authorization; multiple versions or aliases cannot inflate population count.

# Integration

```text
synthetic approved scoped workloads
   ↓
institutional population query
   ↓
performance qualification
```

Check current eligibility and qualified owner records, then record references and evidence status. A consultation result, report, analytical estimate or command acknowledgement confers no financial effect.

# Scalability

No semantic limit is imposed on eligible institutional population query inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `FixtureInvalid`, `CoverageIncomplete`, `BudgetExceeded`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `FixtureId`, `SnapshotId`, `Scope`, `Operations`, `ResultCount`, `Budget`, `PeakMemory`, `RunState`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Create approved overview with 501 institutions across 2 pages and a duplicate display label. Verify exact 501 stable owner keys; cancel after first page and exclude as a completed benchmark.

Original acceptance context: Apply [W](../PUBLIC-FINANCE-ACCEPTANCE-152.md#w) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.
