<!-- Large Catalogue Workload; planned design only, no implementation claimed. -->

# Ownership

This file owns the large catalogue workload contract for Catalogue `benches`. The pinned owner design declares `benches/large_catalogue_workload.rs` at line 2988.

# Does not own

This file does not own Inventory stock/movements, settlement, Procurement awards, legal compliance, accounting recognition, Ledger posting or access grants.

# Invariants

Filter by qualified audience before existence or ranking. Parameterize exact edition, current grants and completeness. Publishing a listing neither grants access to underlying records nor creates a sale; examples and benchmarks are inert. Use owned synthetic fixtures for large catalogue workload; report exact coverage and inputs. No actual fulfillment, machine control or external partner actions.

# Integration

~~~text
pinned catalogue snapshot and public or scoped search policy
   ↓
Large Catalogue Workload
   ↓
authorized query and publication review
~~~

# Scalability

No semantic limit is imposed on eligible large catalogue workload work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CoverageIncomplete`, `ScopeRevoked`, `CursorMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SnapshotId`, `Scope`, `Audience`, `DefinitionEdition`, `Cursor`, `FilterHash`, `ResultStatus`, `PublicationReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An authorized result has 501 products on two pages. Revocation mid-query stops protected metadata exposure; a partial result cannot claim 501 verified items. For the large catalogue workload boundary, assert the named invariant without changing owner state; record missing coverage separately.
