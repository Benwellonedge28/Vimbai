# Ownership

This file owns the index requirements contract for Catalogue `search`. The planned target `src/search/index_requirements.rs` appears in the [pinned master](../../CATALOGUE-DESIGN.md) at pinned source line 1599.

# Does not own

This file does not own Inventory stock/movements, settlement, Procurement awards, legal compliance, accounting recognition, Ledger posting or access grants.

# Invariants

Filter by qualified audience before existence or ranking. Parameterize exact edition, current grants and completeness. Publishing a listing neither grants access to underlying records nor creates a sale; examples and benchmarks are inert. Carry index requirements as an explicit typed record of the search boundary, retaining its evidence status and original subject.

A stale index does not override retirement or disclose another catalogue through a shared code.

# Integration

```text
pinned catalogue snapshot and public or scoped search policy
   ↓
index requirements
   ↓
authorized query and publication review
```

Preserve original scoped source and exact evidence; catalogue definitions, accepted stock movement, independently verified valuation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible index requirements work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CoverageIncomplete`, `ScopeRevoked`, `CursorMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SnapshotId`, `Scope`, `Audience`, `DefinitionEdition`, `Cursor`, `FilterHash`, `ResultStatus`, `PublicationReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Retire indexed item A, leaving stale index and same displayed code in B. A fresh A search returns neither item and no cross-catalogue metadata.

Original acceptance context: Apply [S](../../CATALOGUE-ACCEPTANCE-160.md#s) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
