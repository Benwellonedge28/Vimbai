<!-- Procurement pending operation recovery contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the pending operation recovery contract for Procurement `recovery`. The planned target `src/recovery/pending_operation_recovery.rs` appears in the pinned master at source line 2487.

# Does not own

This file does not own Purchasing order execution, Inventory movement, Budgeting consumption, Accounting recognition, Ledger posting, supplier payments or legal compliance decisions; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Atomic owned commitment and original outcome where supported; lost replies resolve by original operation. Offline candidate has no award/stock effect before authorization. Preserve qualified line/source links on migration; same count/amount is not enough. Resolve pending operation recovery by the original scoped operation with approved current revisions and retained receipt. Do not treat timeout or transport acknowledgement as completion

# Integration

~~~text
original scoped operation and qualified owner records
   ↓
Procurement pending operation recovery contract
   ↓
durable replay and migration qualification
~~~

# Scalability

No semantic limit is imposed on eligible pending operation recovery work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect

# Errors

Return `OutcomeUnknown`, `RevisionConflict`, `MigrationBlocked`, `AuthorityRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `SourceRef`, `Fence`, `OwnerReceipt`, `Outcome`, `MappingEdition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): An approval result commits then reply is lost. Recover the same receipt once; competing or amended payload does not create another award. Swapped suppliers on equal totals block cutover. Exercise the archived pending operation recovery invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect
