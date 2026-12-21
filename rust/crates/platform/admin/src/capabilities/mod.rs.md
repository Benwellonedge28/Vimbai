# Ownership

This file owns the capabilities module surface contract for Admin `capabilities`. The planned target `src/capabilities/mod.rs` appears in the [pinned master](../../ADMIN-DESIGN.md) at source line 898.

Exact planned placement: [pinned master](../../ADMIN-DESIGN.md) at source line 898; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own identity, Book grants, security or ledger policy, deployment execution, data plane records, regulated transactions or arbitrary remote execution.

# Invariants

Keep base, tenant, Book and user settings distinct; overrides affect only explicit fields and cannot grant security rights. Resolve provider readiness separately and stage dependency conflicts. Expose only the mapped local interfaces: `capability.rs`, `capability_category.rs`, `capability_descriptor.rs`, `capability_namespace.rs`, `capability_owner.rs`, `capability_reference.rs`, `capability_registry.rs`, `capability_status.rs`, `capability_version.rs`, `classification/`, `discovery/`, `registration/`, `resolution/`. Importing creates no permission, network action or configuration mutation.

Reconciliation rule: Capability facade separates declared classification, discovery metadata, registry outcome and independent availability/permission observation; a listed descriptor is not ready or granted. Direct child contracts: `capability.rs`, `capability_category.rs`, `capability_descriptor.rs`, `capability_namespace.rs`, `capability_owner.rs`, `capability_reference.rs`, `capability_registry.rs`, `capability_status.rs`, `capability_version.rs`.

# Integration

```text
reviewed catalogue and effective scoped settings
   ↓
capabilities module surface
   ↓
admin configuration publication
```

Preserve original scoped source and exact evidence; registered, authorized, admitted, delivered, applied and independently confirmed are distinct.

# Scalability

No semantic limit is imposed on eligible capabilities module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DependencyUnresolved`, `OverrideOutOfScope`, `ConflictRevision`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `feature_id`, `configuration_revision`, `precedence_ref`, `dependency_refs`, `requested_state`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Mock capability C catalogue visible and registration observed, availability unknown and read denied. Display allowed metadata only and no Book content.

Apply [A02](../../ADMIN-ACCEPTANCE-174.md#a02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
