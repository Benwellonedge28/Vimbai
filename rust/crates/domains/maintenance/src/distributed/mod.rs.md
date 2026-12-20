<!-- Src Distributed interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `coordination_state.rs`, `cross_facility_coordination.rs`, `distributed_resource_reference.rs`, `equipment_partition.rs`, `facility_partition.rs`, `maintenance_authority_assignment.rs`, `organisation_partition.rs`, `partial_failure.rs`. The pinned owner design declares `src/distributed/mod.rs` at line 3043.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Preserve scoped component identities and accepted inspection outcomes. Resolve original writes without duplicate stock or accounting effects and block cross-link migration. Expose the mapped local interfaces: `coordination_state.rs`, `cross_facility_coordination.rs`, `distributed_resource_reference.rs`, `equipment_partition.rs`, `facility_partition.rs`, `maintenance_authority_assignment.rs`, `organisation_partition.rs`, `partial_failure.rs`, `reconciliation.rs`, `remote_work_order.rs`. Loading a module does not activate permissions or change durable state. Verify the declared composition of these previously qualified child contracts: `coordination_state.rs`, `cross_facility_coordination.rs`, `distributed_resource_reference.rs`, `equipment_partition.rs`, `facility_partition.rs`, `maintenance_authority_assignment.rs`, `organisation_partition.rs`, `partial_failure.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
versioned work-order history and verified operation receipts
   ↓
Src Distributed interface composition
   ↓
scoped migration and restart
~~~

# Scalability

No semantic limit is imposed on eligible distributed module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrosswalkMismatch`, `CommitUnknown`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_order_id`, `target_order_id`, `original_operation_id`, `asset_scope`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A crash follows durable work-order acceptance. Retrieve original result only; migration with an equally numbered but mismatched asset is refused. For this module, compare closure over `coordination_state.rs`, `cross_facility_coordination.rs`, `distributed_resource_reference.rs`, `equipment_partition.rs`, `facility_partition.rs`, `maintenance_authority_assignment.rs`, `organisation_partition.rs`, `partial_failure.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
