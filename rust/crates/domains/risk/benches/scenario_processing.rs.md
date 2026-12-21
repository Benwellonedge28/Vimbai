# Ownership

This file owns the scenario processing contract for Risk `benches`. The planned target `benches/scenario_processing.rs` appears in the [pinned master](../RISK-DESIGN.md) at source line 1210.

# Does not own

This file does not own vulnerability testing, automated interventions, security operations, transactions, Accounting recognition or legal findings.

# Invariants

Preserve evidence links and historical treatment decisions through migration. Restoring projection data does not grant access; repeated operations resolve by original scoped ID. Use isolated synthetic scenario processing data; assert owned outcome, exact values and absence of unintended owner writes. Timing alone is not acceptance.

Scenario processing benchmark fixes assumption edition and input ordering before comparing deterministic results.

# Integration

```text
versioned risk snapshots and approved migration decisions
   ↓
scenario processing
   ↓
safe restart and cutover owners
```

Preserve original scoped source and exact evidence; proposed, registered, measured, recognized, settled, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible scenario processing work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrosswalkMismatch`, `StaleSource`, `CommitUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `scope_ref`, `source_id`, `target_id`, `checkpoint`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two reordered inputs under the same fictional scenario produce identical result and provenance; changed assumptions remain a separate version.

Apply [R06](../RISK-ACCEPTANCE-171.md#r06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
