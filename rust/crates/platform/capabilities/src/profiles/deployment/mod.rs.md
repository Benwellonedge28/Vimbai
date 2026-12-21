# Ownership

This file owns the profiles / deployment module surface contract for Capabilities `profiles/deployment`. The planned target `src/profiles/deployment/mod.rs` appears in the [pinned master](../../../CAPABILITIES-DESIGN.md) at pinned source line 895.

# Does not own

This file does not own Book profiles, identity, access grants, billing, domain execution, financial effects or runtime deployment.

# Invariants

Profile activation is a typed compatible selection, not a new Book grant. Preserve legacy profile history; unsupported/unknown IDs cannot infer Personal or Business silently. Expose the mapped local interfaces: `contract.rs`, `resolution.rs`. Importing has no payment, authority, activation or execution side effects.

Resolve deployment profile and provider observations separately to avoid applying another deployment's capabilities.

# Integration

```text
verified Book profile and versioned capability set
   ↓
profiles / deployment module surface
   ↓
Flutter presentation and qualified resolution
```

Preserve original scoped source and exact evidence; published plan or descriptor, eligible, authorized, available, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible profiles / deployment module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProfileAmbiguous`, `ConfigurationConflict`, `MigrationUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_type_id`, `profile_revision`, `capability_id`, `legacy_mapping_ref`, `configuration_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A hosted profile verifies managed backup but offline profile has no such provider; offline view must not claim readiness.

Original acceptance context: Apply [C02](../../../CAPABILITIES-ACCEPTANCE-168.md#c02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
