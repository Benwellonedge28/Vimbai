<!-- Cargo Information Access typed evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the cargo information access contract for Logistics `security`. The pinned owner design declares `src/security/cargo_information_access.rs` at line 2851.

# Does not own

This file does not own Transport execution, Inventory stock, carrier actions, physical handling/control, Accounting recognition, ledger posting, settlement or official clearance decisions.

# Invariants

Use exact original identity and atomically recorded outcome where qualified. Provisional offline state and replica acknowledgement are not acceptance. Restore does not grant writer access. Preserve rates, route references and source history without exposing protected locations; benchmark only inert fixtures. Attach cargo information access to the exact named security boundary, keeping claimed, accepted and independently verified status separate.

# Integration

~~~text
original scoped operation, checkpoints and authoritative consignment evidence
   ↓
Cargo Information Access typed evidence
   ↓
durable logistics replay and authorized reads
~~~

# Scalability

No semantic limit is imposed on eligible cargo information access work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `ScopeRevoked`, `MigrationBlocked`, `VersionConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `Fence`, `OriginalPayload`, `SourceCutoff`, `OwnerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Custody acceptance of seven cartons commits and trace of reply is lost. Resolve original receipt once; no duplicated quantity. Any migration maintaining counts but exchanging custodians is blocked. For this typed boundary: Provide independently qualified `SourceCutoff` for prior `ExpectedRevision` A and an unavailable source for B. The reported `Outcome` for B remains unqualified; A and its evidence remain unchanged. Use a local synthetic fixture; observe no source writes.
