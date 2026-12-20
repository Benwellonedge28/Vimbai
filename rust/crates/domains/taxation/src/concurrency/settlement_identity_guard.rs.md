<!-- Taxation settlement identity guard contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the settlement identity guard contract for Taxation `concurrency`. The planned target `src/concurrency/settlement_identity_guard.rs` appears in the pinned master at source line 2807.

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only; no external dispatch, physical control, or financial effect.

# Invariants

No duplicate effects. Preserve original return/assessment, taxpayer, jurisdiction, currency and exact source. Offline authority is provisional before current qualification; resolve by original ID after uncertain result. Matching totals are not valid migration if taxpayer identifiers differ. Keep settlement identity guard pinned to exact taxpayer or subject scope and owner receipt. Prepared, acknowledged, accepted and settled are distinct. No external effect is authorized here.

# Integration

~~~text
original scoped operation, policy revision and qualified receipt
   ↓
Taxation settlement identity guard contract
   ↓
recoverable tax observations and cutover
~~~

# Scalability

No semantic limit is imposed on eligible settlement identity guard work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `MigrationBlocked`, `ScopeRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `Fence`, `ExpectedRevision`, `PackageEdition`, `ReceiptRef`, `Outcome`, `CutoverState`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Restore one recorded result after a lost ACK with original ID; no duplicate assessment. A taxpayer-swapped pair with equal totals blocks cutover, preserving legacy records. Separate synthetic fixture: Internal test-only record, with a supplied fictional policy and no legal determination or filing: Reuse the display label of settlement identity guard on a different exact identifier in a second owner namespace. The qualified first identifier stays distinct and the second cannot inherit its classification, relationship or authority.
