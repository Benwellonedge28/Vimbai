# Ownership

This file owns the location privacy contract for Logistics `privacy`. The planned target `src/privacy/location_privacy.rs` appears in the [pinned master](../../LOGISTICS-DESIGN.md) at source line 2876.

# Does not own

This file does not own Transport execution, Inventory stock, carrier actions, physical handling/control, Accounting recognition, ledger posting, settlement or official clearance decisions.

# Invariants

Use exact original identity and atomically recorded outcome where qualified. Provisional offline state and replica acknowledgement are not acceptance. Restore does not grant writer access. Preserve rates, route references and source history without exposing protected locations; benchmark only inert fixtures. Attach location privacy to the exact named privacy boundary, keeping claimed, accepted and independently verified status separate.

For ordinary stationery return records, location metadata is governed by current exact record scope and field-level access; cached receipt may not disclose restricted address.

# Integration

```text
original scoped operation, checkpoints and authoritative consignment evidence
   ↓
location privacy
   ↓
durable logistics replay and authorized reads
```

Preserve original scoped source and exact evidence; approved award, dispatched quantity, accepted receipt and durable accounting/financial evidence are distinct.

# Scalability

No semantic limit is imposed on eligible location privacy work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `ScopeRevoked`, `MigrationBlocked`, `VersionConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `Fence`, `OriginalPayload`, `SourceCutoff`, `OwnerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A return receipt's authorized projection exposes ID but conceals a synthetic street address after grant revocation; no address appears in diagnostics.

Apply [S](../../LOGISTICS-ACCEPTANCE-161.md#s) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
