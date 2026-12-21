# Ownership

This file owns the distributed / sovereignty module surface contract for Taxation `distributed/sovereignty`. The planned target `src/distributed/sovereignty/mod.rs` appears in the [pinned master](../../../TAXATION-DESIGN.md) at source line 2779.

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only.

# Invariants

No duplicate effects. Preserve original return/assessment, taxpayer, jurisdiction, currency and exact source. Offline authority is provisional before current qualification; resolve by original ID after uncertain result. Matching totals are not valid migration if taxpayer identifiers differ. Expose mapped local interfaces: `cross_border_tax_evidence.rs`, `data_residency_binding.rs`, `federated_disclosure.rs`, `local_tax_authority.rs`, `sovereign_verification.rs`. Importing them does not activate policy or perform an external action.

The descriptor retains placement scope and original owner's record reference separately from observed availability.

# Integration

```text
original scoped operation, policy revision and qualified receipt
   ↓
distributed / sovereignty module surface
   ↓
recoverable tax observations and cutover
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible distributed / sovereignty module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `MigrationBlocked`, `ScopeRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `Fence`, `ExpectedRevision`, `PackageEdition`, `ReceiptRef`, `Outcome`, `CutoverState`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A record scoped to Book A is available in a local snapshot, while B is unavailable; do not replace B evidence with A.

Apply [J](../../../TAXATION-ACCEPTANCE-162.md#j) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
