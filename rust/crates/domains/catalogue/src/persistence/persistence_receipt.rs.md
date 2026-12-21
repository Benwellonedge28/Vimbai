<!-- Catalogue persistence receipt contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the persistence receipt contract for Catalogue `persistence`. The planned target `src/persistence/persistence_receipt.rs` appears in the pinned master at source line 1800.

# Does not own

This file does not own Inventory stock/movements, settlement, Procurement awards, legal compliance, accounting recognition, Ledger posting or access grants; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Stage independently validated batches under original IDs. Release no partial publication without explicit defined scope and outcome. Unknown commit resolves by original operation; migration must compare qualified product/offer and source links, not only counts. For persistence receipt, bind current stock or source scope, exact quantity and owner evidence. Requested, observed, accepted and posted effects remain independent

# Integration

~~~text
original scoped command, evidence and immutable signed-off revision
   ↓
Catalogue persistence receipt contract
   ↓
catalogue persistence and migration/compatibility
~~~

# Scalability

No semantic limit is imposed on eligible persistence receipt work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect

# Errors

Return `OutcomeUnknown`, `MappingAmbiguous`, `RevisionConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `Edition`, `SourceDigestRef`, `SourceRowId`, `OwnerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Import two products, commit one qualified staged batch and lose reply. Resolve original operation before retry. Same count with swapped vendor links blocks migration and preserves the active catalogue. Exercise the archived persistence receipt invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect
