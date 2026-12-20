<!-- Catalogue active offering counts contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the active offering counts contract for Catalogue `statistics`. The planned target `src/statistics/active_offering_counts.rs` appears in the pinned master at source line 1635.

# Does not own

This file does not own Inventory stock/movements, settlement, Procurement awards, legal compliance, accounting recognition, Ledger posting or access grants; no live communications, procurement execution or stock/financial effects.

# Invariants

Filter by qualified audience before existence or ranking. Parameterize exact edition, current grants and completeness. Publishing a listing neither grants access to underlying records nor creates a sale; examples and benchmarks are inert. For active offering counts, reconcile exact original references and amounts by cutoff; mismatched linkage or unexplained residual remains independently visible

# Integration

~~~text
pinned catalogue snapshot and public or scoped search policy
   ↓
Catalogue active offering counts contract
   ↓
authorized query and publication review
~~~

# Scalability

No semantic limit is imposed on eligible active offering counts work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect

# Errors

Return `CoverageIncomplete`, `ScopeRevoked`, `CursorMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved

# Serialization

Version `SnapshotId`, `Scope`, `Audience`, `DefinitionEdition`, `Cursor`, `FilterHash`, `ResultStatus`, `PublicationReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ

# Testing

**Proposed; NotRun.** Scenario anchor—not runtime evidence: An authorized result has 501 products on two pages. Revocation mid-query stops protected metadata exposure; a partial result cannot claim 501 verified items. Check the active offering counts boundary against the named owner proof.
