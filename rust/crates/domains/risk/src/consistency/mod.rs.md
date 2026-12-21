# Ownership

This file owns the consistency module surface contract for Risk `consistency`. The planned target `src/consistency/mod.rs` appears in the [pinned master](../../RISK-DESIGN.md) at source line 1079.

Exact planned location: [pinned master](../../RISK-DESIGN.md) line 1079; design only, not implementation or execution evidence.

# Does not own

This file does not own vulnerability testing, automated interventions, security operations, transactions, Accounting recognition or legal findings.

# Invariants

Preserve evidence links and historical treatment decisions through migration. Restoring projection data does not grant access; repeated operations resolve by original scoped ID. Expose the mapped local interfaces: `assessment_preconditions.rs`, `conflict_detection.rs`, `exposure_consistency.rs`, `idempotency_context.rs`, `invariant_validation.rs`, `limit_consistency.rs`, `operation_identity.rs`, `version_preconditions.rs`. Importing the module commits nothing and changes no authority.

Reconciliation rule: Consistency projection records exact conflicting versions independently of accepted source history. Exact direct child contracts: `assessment_preconditions.rs`, `conflict_detection.rs`, `exposure_consistency.rs`, `idempotency_context.rs`, `invariant_validation.rs`, `limit_consistency.rs`, `operation_identity.rs`, `version_preconditions.rs`.

# Integration

```text
versioned risk snapshots and approved migration decisions
   ↓
consistency module surface
   ↓
safe restart and cutover owners
```

Preserve original scoped source and exact evidence; proposed, registered, measured, recognized, settled, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible consistency module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrosswalkMismatch`, `StaleSource`, `CommitUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `scope_ref`, `source_id`, `target_id`, `checkpoint`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Observation R1 and R2 differ for the same scoped item; report conflict and preserve both observed identities.

Apply [R06](../../RISK-ACCEPTANCE-171.md#r06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
