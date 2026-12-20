<!-- Appropriation Authority Lookup; planned design only, no implementation claimed. -->

# Ownership

This file owns the appropriation authority lookup contract for Public Finance `benches`. Planned target `benches/appropriation_authority_lookup.rs` appears in the [pinned master](../PUBLIC-FINANCE-DESIGN.md) at source line 4217. No Rust crate exists here at this pin. The pinned owner design declares `benches/appropriation_authority_lookup.rs` at line 4217.

# Does not own

This file does not own Budgeting consumption, Accounting recognition, Ledger posting, Treasury cash execution, legal determinations, access grants, or changes to source-owned records. It does not move money.

# Invariants

Run bounded repeatable workloads with exact outputs and scope coverage. Performance is not legal authorization or production verification. Benchmark appropriation authority lookup on inert fixtures with an explicit size, budget and retained output coverage; distinguish full from cancelled or withheld results.

# Integration

~~~text
synthetic approved scoped workloads
   ↓
Appropriation Authority Lookup
   ↓
performance qualification
~~~

# Scalability

No semantic limit is imposed on eligible appropriation authority lookup inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `FixtureInvalid`, `CoverageIncomplete`, `BudgetExceeded`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `FixtureId`, `SnapshotId`, `Scope`, `Operations`, `ResultCount`, `Budget`, `PeakMemory`, `RunState`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. Track 501 qualified authority lookups with explicit budget and complete evidence. Cancellation returns partial progress without implying fiscal eligibility. At the appropriation authority lookup boundary, verify that benchmark appropriation authority lookup on inert fixtures with an explicit size, budget and retained output coverage; distinguish full from cancelled or withheld results. Record unfinished coverage separately.
