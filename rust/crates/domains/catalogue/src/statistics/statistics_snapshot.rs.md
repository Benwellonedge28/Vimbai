<!-- Catalogue statistics snapshot contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the statistics snapshot contract for Catalogue `statistics`. The planned target `src/statistics/statistics_snapshot.rs` appears in the pinned master at source line 1638.

# Does not own

This file does not own Inventory stock/movements, settlement, Procurement awards, legal compliance, accounting recognition, Ledger posting or access grants; no live external communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Filter by qualified audience before existence or ranking. Parameterize exact edition, current grants and completeness. Publishing a listing neither grants access to underlying records nor creates a sale; examples and benchmarks are inert. Pin statistics snapshot to exact scope and edition; a label or a current listing cannot reinterpret already accepted records

# Integration

~~~text
pinned catalogue snapshot and public or scoped search policy
   ↓
Catalogue statistics snapshot contract
   ↓
authorized query and publication review
~~~

# Scalability

No semantic limit is imposed on eligible statistics snapshot work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect

# Errors

Return `CoverageIncomplete`, `ScopeRevoked`, `CursorMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved

# Serialization

Version `SnapshotId`, `Scope`, `Audience`, `DefinitionEdition`, `Cursor`, `FilterHash`, `ResultStatus`, `PublicationReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): An authorized result has 501 products on two pages. Revocation mid-query stops protected metadata exposure; a partial result cannot claim 501 verified items. Check the archived statistics snapshot invariant at this exact owner boundary. Assert that missing or incompatible proof does not qualify a new dependent effect
