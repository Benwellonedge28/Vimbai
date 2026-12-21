# Ownership

This file owns the redaction requirements contract for Logistics `privacy`. The planned target `src/privacy/redaction_requirements.rs` appears in the [pinned master](../../LOGISTICS-DESIGN.md) at source line 2880.

# Does not own

This file does not own Transport execution, Inventory stock, carrier actions, physical handling/control, Accounting recognition, ledger posting, settlement or official clearance decisions.

# Invariants

Use exact original identity and atomically recorded outcome where qualified. Provisional offline state and replica acknowledgement are not acceptance. Restore does not grant writer access. Preserve rates, route references and source history without exposing protected locations; benchmark only inert fixtures. Attach redaction requirements to the exact named privacy boundary, keeping claimed, accepted and independently verified status separate.

Apply redaction to every ordinary receipts projection, including nested attachment metadata, without rewriting the immutable original receipt digest.

# Integration

```text
original scoped operation, checkpoints and authoritative consignment evidence
   ↓
redaction requirements
   ↓
durable logistics replay and authorized reads
```

Preserve original scoped source and exact evidence; approved award, dispatched quantity, accepted receipt and durable accounting/financial evidence are distinct.

# Scalability

No semantic limit is imposed on eligible redaction requirements work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `ScopeRevoked`, `MigrationBlocked`, `VersionConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `Fence`, `OriginalPayload`, `SourceCutoff`, `OwnerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A stationery return attachment embeds a customer address in its metadata; an authorized redacted export omits address while preserving original receipt identity and external digest reference.

Apply [S](../../LOGISTICS-ACCEPTANCE-161.md#s) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
