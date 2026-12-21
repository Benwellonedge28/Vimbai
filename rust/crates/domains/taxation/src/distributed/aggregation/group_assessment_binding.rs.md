<!-- Taxation group assessment binding contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the group assessment binding contract for Taxation `distributed/aggregation`. The planned target `src/distributed/aggregation/group_assessment_binding.rs` appears in the pinned master at source line 2773.

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only; no external dispatch, physical control, or financial effect.

# Invariants

No duplicate effects. Preserve original return/assessment, taxpayer, jurisdiction, currency and exact source. Offline authority is provisional before current qualification; resolve by original ID after uncertain result. Matching totals are not valid migration if taxpayer identifiers differ. For group assessment binding, require qualified source, scope, method, cutoff and completeness. Evidence presence alone and an empty sample cannot qualify a passed control.

# Integration

~~~text
original scoped operation, policy revision and qualified receipt
   ↓
Taxation group assessment binding contract
   ↓
recoverable tax observations and cutover
~~~

# Scalability

No semantic limit is imposed on eligible group assessment binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `MigrationBlocked`, `ScopeRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `Fence`, `ExpectedRevision`, `PackageEdition`, `ReceiptRef`, `Outcome`, `CutoverState`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Restore one recorded result after a lost ACK with original ID; no duplicate assessment. A taxpayer-swapped pair with equal totals blocks cutover, preserving legacy records. Separate synthetic fixture: Internal test-only record, with a supplied fictional policy and no legal determination or filing: Keep the numeric values equal but substitute the scoped group assessment binding evidence from another Book or owner revision. The result remains unqualified; neither source record is rewritten.
