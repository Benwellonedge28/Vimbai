# Ownership

This file owns the model diagnostics contract for Risk `diagnostics`. The planned target `src/diagnostics/model_diagnostics.rs` appears in the [pinned master](../../RISK-DESIGN.md) at source line 1138.

# Does not own

This file does not own vulnerability testing, automated interventions, security operations, transactions, Accounting recognition or legal findings.

# Invariants

Preserve evidence links and historical treatment decisions through migration. Restoring projection data does not grant access; repeated operations resolve by original scoped ID. For model diagnostics, pin method, inputs, exact units, cutoff and provenance. Keep observed facts, assumptions and calculations distinct, and reject missing or incompatible inputs.

Preserve the exact failed model input rather than diagnosing the whole Book from a placeholder result.

# Integration

```text
versioned risk snapshots and approved migration decisions
   ↓
model diagnostics
   ↓
safe restart and cutover owners
```

Preserve original scoped source and exact evidence; proposed, registered, measured, recognized, settled, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible model diagnostics work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrosswalkMismatch`, `StaleSource`, `CommitUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `scope_ref`, `source_id`, `target_id`, `checkpoint`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Model v3 missing a volatility observation records incomplete coverage with no synthesized volatility.

Apply [R06](../../RISK-ACCEPTANCE-171.md#r06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
