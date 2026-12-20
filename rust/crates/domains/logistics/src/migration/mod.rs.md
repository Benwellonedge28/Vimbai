<!-- Src Migration module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named migration module interfaces, including `cargo_mapping.rs`, `carrier_mapping.rs`, `consignment_mapping.rs`, `custody_history_mapping.rs`, `delivery_history_mapping.rs`, `location_mapping.rs`, `network_mapping.rs`, `open_shipment_mapping.rs`, `reconciliation.rs`, `shipment_mapping.rs`, `source_mapping.rs`, `tracking_history_mapping.rs`, `validation.rs`. The pinned owner design declares `src/migration/mod.rs` at line 2943.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Use exact original identity and atomically recorded outcome where qualified. Provisional offline state and replica acknowledgement are not acceptance. Restore does not grant writer access. Preserve rates, route references and source history without exposing protected locations; benchmark only inert fixtures. Expose the mapped child interfaces: `cargo_mapping.rs`, `carrier_mapping.rs`, `consignment_mapping.rs`, `custody_history_mapping.rs`, `delivery_history_mapping.rs`, `location_mapping.rs`, `network_mapping.rs`, `open_shipment_mapping.rs`, `reconciliation.rs`, `shipment_mapping.rs`, `source_mapping.rs`, `tracking_history_mapping.rs`, `validation.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods. Expose each previously verified child interface only in its declared role: `cargo_mapping.rs`, `carrier_mapping.rs`, `consignment_mapping.rs`, `custody_history_mapping.rs`, `delivery_history_mapping.rs`, `location_mapping.rs`, `network_mapping.rs`, `open_shipment_mapping.rs`, `reconciliation.rs`, `shipment_mapping.rs`, `source_mapping.rs`, `tracking_history_mapping.rs`, `validation.rs`. Importing the group dispatches no work.

# Integration

~~~text
original scoped operation, checkpoints and authoritative consignment evidence
   ↓
Src Migration module boundary
   ↓
durable logistics replay and authorized reads
~~~

# Scalability

No semantic limit is imposed on eligible migration module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `ScopeRevoked`, `MigrationBlocked`, `VersionConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `Fence`, `OriginalPayload`, `SourceCutoff`, `OwnerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Custody acceptance of seven cartons commits and trace of reply is lost. Resolve original receipt once; no duplicated quantity. Any migration maintaining counts but exchanging custodians is blocked. In a synthetic composition fixture, import each previously qualified child (`cargo_mapping.rs`, `carrier_mapping.rs`, `consignment_mapping.rs`, `custody_history_mapping.rs`, `delivery_history_mapping.rs`, `location_mapping.rs`, `network_mapping.rs`, `open_shipment_mapping.rs`, `reconciliation.rs`, `shipment_mapping.rs`, `source_mapping.rs`, `tracking_history_mapping.rs`, `validation.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
