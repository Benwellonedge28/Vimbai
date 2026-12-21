<!-- Logistics recovery verification contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the recovery verification contract for Logistics `recovery`. The planned target `src/recovery/recovery_verification.rs` appears in the pinned master at source line 2824.

# Does not own

This file does not own Transport execution, Inventory stock, carrier actions, physical handling/control, Accounting recognition, ledger posting, settlement or official clearance decisions; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Use exact original identity and atomically recorded outcome where qualified. Provisional offline state and replica acknowledgement are not acceptance. Restore does not grant writer access. Preserve rates, route references and source history without exposing protected locations; benchmark only inert fixtures. Resolve recovery verification by the original scoped operation with approved current revisions and retained receipt. Do not treat timeout or transport acknowledgement as completion.

# Integration

~~~text
original scoped operation, checkpoints and authoritative consignment evidence
   ↓
Logistics recovery verification contract
   ↓
durable logistics replay and authorized reads
~~~

# Scalability

No semantic limit is imposed on eligible recovery verification work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `ScopeRevoked`, `MigrationBlocked`, `VersionConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `Fence`, `OriginalPayload`, `SourceCutoff`, `OwnerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Custody acceptance of seven cartons commits and trace of reply is lost. Resolve original receipt once; no duplicated quantity. Any migration maintaining counts but exchanging custodians is blocked. Verify the recovery verification result tracks its own scoped evidence; an unavailable owner result stays unresolved.
