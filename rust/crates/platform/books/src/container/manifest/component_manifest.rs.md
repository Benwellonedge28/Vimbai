<!-- Container / component manifest; planned design only, no implementation claimed. -->

# Ownership

This file owns the component manifest contract for Books `container/manifest`. The planned target `src/container/manifest/component_manifest.rs` appears in the [pinned master](../../../BOOKS-DESIGN.md) at source line 805.

# Does not own

This file does not own organisation authority, identity, role grants, ledger posting, Accounting rules, pricing or replication transport. No protected effect is executed here.

# Invariants

Use approved library interfaces for package integrity and confidentiality; never design new primitives. Verify actual package bytes and scope before reference activation; transport metadata is not verified content. For component manifest, bind the container / manifest record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states. Only original scoped Book evidence qualifies history; it cannot enable sync, activate a writer, or change access.

# Integration

~~~text
authorized versioned Book package and approved library interfaces
   ↓
Container / component manifest
   ↓
verified package reader and selected importer
~~~

# Scalability

No semantic limit is imposed on eligible component manifest work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ContainerUnsupported`, `ScopeMismatch`, `PackageUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `container_edition`, `book_id`, `manifest_revision`, `scope_ref`, `compatibility_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/container/manifest/component_manifest.rs, use an isolated fixture for this contract: For component manifest, bind the container / manifest record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.

## As built, 2027-01-02

Built in `component_manifest.rs`. Tested by `a_component_entry_round_trips`.
