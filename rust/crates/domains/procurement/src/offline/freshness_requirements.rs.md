<!-- Freshness requirements; planned design only, no implementation claimed. -->

# Ownership

This file owns the freshness requirements contract for Procurement `offline`. The pinned owner design declares `src/offline/freshness_requirements.rs` at line 2342.

# Does not own

This file does not own Purchasing order execution, Inventory movement, Budgeting consumption, Accounting recognition, Ledger posting, supplier payments or legal compliance decisions.

# Invariants

Atomic owned commitment and original outcome where supported; lost replies resolve by original operation. Offline candidate has no award/stock effect before authorization. Preserve qualified line/source links on migration; same count/amount is not enough. Attach freshness requirements to the exact named offline boundary, keeping claimed, accepted and independently verified status separate.

# Integration

~~~text
original scoped operation and qualified owner records
   ↓
Freshness requirements
   ↓
durable replay and migration qualification
~~~

# Scalability

No semantic limit is imposed on eligible freshness requirements work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `RevisionConflict`, `MigrationBlocked`, `AuthorityRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `SourceRef`, `Fence`, `OwnerReceipt`, `Outcome`, `MappingEdition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Original named scenario: An approval result commits then reply is lost. Recover the same receipt once; competing or amended payload does not create another award. Swapped suppliers on equal totals block cutover. Module-only assertion: An offline approval copy that predates current authority expiry remains draft evidence. Reconnection without current qualification cannot prove approval applied.
