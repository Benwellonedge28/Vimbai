# Ownership

This file owns the distributed workloads contract for Catalogue `benches`. The planned target `benches/distributed_workloads.rs` appears in the [pinned master](../CATALOGUE-DESIGN.md) at source line 2987.

Exact planned placement: [pinned master](../CATALOGUE-DESIGN.md) at source line 2987; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Inventory stock/movements, settlement, Procurement awards, legal compliance, accounting recognition, Ledger posting or access grants.

# Invariants

Filter by qualified audience before existence or ranking. Parameterize exact edition, current grants and completeness. Publishing a listing neither grants access to underlying records nor creates a sale; examples and benchmarks are inert. Use owned synthetic fixtures for distributed workloads; report exact coverage and inputs. No actual fulfillment, machine control or external partner actions.

Reconciliation rule: Benchmark partitioned read-only catalogue listing using the same scoped cut; merge distinct record identities and expose incomplete results rather than zero counts.

# Integration

```text
pinned catalogue snapshot and public or scoped search policy
   ↓
distributed workloads
   ↓
authorized query and publication review
```

Preserve original scoped source and exact evidence; catalogue definitions, accepted stock movement, independently verified valuation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible distributed workloads work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CoverageIncomplete`, `ScopeRevoked`, `CursorMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SnapshotId`, `Scope`, `Audience`, `DefinitionEdition`, `Cursor`, `FilterHash`, `ResultStatus`, `PublicationReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two synthetic slices return 60 and 40 nonoverlapping stationery IDs; assert 100 when both complete and partial 60 with missing slice noted otherwise.

Apply [S](../CATALOGUE-ACCEPTANCE-160.md#s) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
