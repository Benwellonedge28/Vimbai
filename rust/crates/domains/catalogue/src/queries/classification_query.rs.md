<!-- Catalogue classification query contract; planned design only, no implementation claimed. -->

# Ownership

This file owns Owns the scoped classification query administrative evidence boundary in queries; reconcile its original source and edition.

# Does not own

This file does not own Inventory stock/movements, settlement, Procurement awards, legal compliance, accounting recognition, Ledger posting or access grants; no live communications, procurement execution or stock/financial effects.

# Invariants

Filter by qualified audience before existence or ranking. Parameterize exact edition, current grants and completeness. Publishing a listing neither grants access to underlying records nor creates a sale; examples and benchmarks are inert. Check current authorization, intended audience and fixed snapshot for classification query. Denied or incomplete status may not reveal hidden records or sound complete

# Integration

~~~text
pinned catalogue snapshot and public or scoped search policy
   ↓
Catalogue classification query contract
   ↓
authorized query and publication review
~~~

# Scalability

No semantic limit is imposed on eligible classification query work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results. Use the scoped classification query key as the resume lower bound and mark incomplete output

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect

# Errors

Return `CoverageIncomplete`, `ScopeRevoked`, `CursorMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved

# Serialization

Version `SnapshotId`, `Scope`, `Audience`, `DefinitionEdition`, `Cursor`, `FilterHash`, `ResultStatus`, `PublicationReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ

# Testing

**Proposed; NotRun.** At the classification query boundary, exercise Rev176 S with both its qualified proof and one wrong-scope or missing proof of the same type. Capture original result and explicit no-effect evidence; NotRun
