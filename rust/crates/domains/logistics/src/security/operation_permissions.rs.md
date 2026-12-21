# Ownership

This file owns the operation permissions contract for Logistics `security`. The planned target `src/security/operation_permissions.rs` appears in the [pinned master](../../LOGISTICS-DESIGN.md) at source line 2846.

Exact owning design pin: [rust/crates/domains/logistics/LOGISTICS-DESIGN.md:2846](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/logistics/LOGISTICS-DESIGN.md#L2846).

# Does not own

This file does not own Transport execution, Inventory stock, carrier actions, physical handling/control, Accounting recognition, ledger posting, settlement or official clearance decisions.

# Invariants

Use exact original identity and atomically recorded outcome where qualified. Provisional offline state and replica acknowledgement are not acceptance. Restore does not grant writer access. Preserve rates, route references and source history without exposing protected locations; benchmark only inert fixtures. Attach operation permissions to the exact named security boundary, keeping claimed, accepted and independently verified status separate.

**File-specific invariant:** An ordinary logistics work-report review-document pointer retains exact operation and scope metadata independently of actual authorization, shipment or inventory receipt. Reader cannot execute effects.

# Integration

```text
original scoped operation, checkpoints and authoritative consignment evidence
   ↓
operation permissions
   ↓
durable logistics replay and authorized reads
```

Preserve original scoped source and exact evidence; approved award, dispatched quantity, accepted receipt and durable accounting/financial evidence are distinct.

# Scalability

No semantic limit is imposed on eligible operation permissions work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `ScopeRevoked`, `MigrationBlocked`, `VersionConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `Fence`, `OriginalPayload`, `SourceCutoff`, `OwnerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [S](../../LOGISTICS-ACCEPTANCE-161.md#s) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Fictional stationery shipment request Q has external review reference, no carrier acceptance or receipt. Reader shows request review and outcome unknown.

Original acceptance trace: `rust/crates/domains/logistics/LOGISTICS-ACCEPTANCE-161.md#s`. This is design qualification only; execution and owner acceptance remain NotRun.
