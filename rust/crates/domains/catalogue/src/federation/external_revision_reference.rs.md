<!-- Catalogue external revision reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the external revision reference contract for Catalogue `federation`. The planned target `src/federation/external_revision_reference.rs` appears in the pinned master at source line 1930.

# Does not own

This file does not own Inventory stock/movements, settlement, Procurement awards, legal compliance, accounting recognition, Ledger posting or access grants; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Stage independently validated batches under original IDs. Release no partial publication without explicit defined scope and outcome. Unknown commit resolves by original operation; migration must compare qualified product/offer and source links, not only counts. Link qualified external revision reference to stable source, version, scope and typed status; presence of a reference does not itself establish completed operation

# Integration

~~~text
original scoped command, evidence and immutable signed-off revision
   ↓
Catalogue external revision reference contract
   ↓
catalogue persistence and migration/compatibility
~~~

# Scalability

No semantic limit is imposed on eligible external revision reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect

# Errors

Return `OutcomeUnknown`, `MappingAmbiguous`, `RevisionConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `Edition`, `SourceDigestRef`, `SourceRowId`, `OwnerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Import two products, commit one qualified staged batch and lose reply. Resolve original operation before retry. Same count with swapped vendor links blocks migration and preserves the active catalogue. Exercise the archived external revision reference invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect
