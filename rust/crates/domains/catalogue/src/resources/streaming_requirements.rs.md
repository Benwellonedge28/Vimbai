# Ownership

This file owns the streaming requirements contract for Catalogue `resources`. The planned target `src/resources/streaming_requirements.rs` appears in the [pinned master](../../CATALOGUE-DESIGN.md) at pinned source line 2373.

# Does not own

This file does not own Inventory stock/movements, settlement, Procurement awards, legal compliance, accounting recognition, Ledger posting or access grants.

# Invariants

Stage independently validated batches under original IDs. Release no partial publication without explicit defined scope and outcome. Unknown commit resolves by original operation; migration must compare qualified product/offer and source links, not only counts. Carry streaming requirements as an explicit typed record of the resources boundary, retaining its evidence status and original subject.

Streaming resumes against the original scoped edition; interruption must not result in a completed export.

# Integration

```text
original scoped command, evidence and immutable signed-off revision
   ↓
streaming requirements
   ↓
catalogue persistence and migration/compatibility
```

Preserve original scoped source and exact evidence; catalogue definitions, accepted stock movement, independently verified valuation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible streaming requirements work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `MappingAmbiguous`, `RevisionConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `Edition`, `SourceDigestRef`, `SourceRowId`, `OwnerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Interrupt after two of four rows, insert another current row, then resume the pinned edition. Only the remaining two original rows arrive and completion is recorded once.

Original acceptance context: Apply [R](../../CATALOGUE-ACCEPTANCE-160.md#r) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
