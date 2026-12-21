<!-- Capabilities / implementation availability; planned design only, no implementation claimed. -->

# Ownership

This file owns the implementation availability contract for Admin `capabilities/resolution`. The planned target `src/capabilities/resolution/implementation_availability.rs` appears in the [pinned master](../../../ADMIN-DESIGN.md) at source line 934.

# Does not own

This file does not own identity, Book grants, security or ledger policy, deployment execution, data plane records, regulated transactions or arbitrary remote execution. No protected effect is executed here.

# Invariants

Keep base, tenant, Book and user settings distinct; overrides affect only explicit fields and cannot grant security rights. Resolve provider readiness separately and stage dependency conflicts. For implementation availability, distinguish declared catalogue state and target profile from observed readiness or verified deployment. Missing evidence keeps status explicit and cannot change access. This record is administrative status only. No deployment, restart, maintenance execution, feature enablement, or authority change follows from it.

# Integration

~~~text
reviewed catalogue and effective scoped settings
   ↓
Capabilities / implementation availability
   ↓
admin configuration publication
~~~

# Scalability

No semantic limit is imposed on eligible implementation availability work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DependencyUnresolved`, `OverrideOutOfScope`, `ConflictRevision`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `feature_id`, `configuration_revision`, `precedence_ref`, `dependency_refs`, `requested_state`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/capabilities/resolution/implementation_availability.rs, use an isolated fixture for this contract: For implementation availability, distinguish declared catalogue state and target profile from observed readiness or verified deployment. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
