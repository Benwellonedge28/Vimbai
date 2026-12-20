<!-- Logistics shared delivery evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the shared delivery evidence contract for Logistics `federation`. The planned target `src/federation/shared_delivery_evidence.rs` appears in the pinned master at source line 2747.

# Does not own

This file does not own Transport execution, Inventory stock, carrier actions, physical handling/control, Accounting recognition, ledger posting, settlement or official clearance decisions; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Use exact original identity and atomically recorded outcome where qualified. Provisional offline state and replica acknowledgement are not acceptance. Restore does not grant writer access. Preserve rates, route references and source history without exposing protected locations; benchmark only inert fixtures. For shared delivery evidence use original scoped line/consignment and exact quantity. Arrival, custody, accepted stock and posted costs require separate owner evidence.

# Integration

~~~text
original scoped operation, checkpoints and authoritative consignment evidence
   ↓
Logistics shared delivery evidence contract
   ↓
durable logistics replay and authorized reads
~~~

# Scalability

No semantic limit is imposed on eligible shared delivery evidence work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `ScopeRevoked`, `MigrationBlocked`, `VersionConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `Fence`, `OriginalPayload`, `SourceCutoff`, `OwnerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Custody acceptance of seven cartons commits and trace of reply is lost. Resolve original receipt once; no duplicated quantity. Any migration maintaining counts but exchanging custodians is blocked. Verify the shared delivery evidence result tracks its own scoped evidence; an unavailable owner result stays unresolved.
