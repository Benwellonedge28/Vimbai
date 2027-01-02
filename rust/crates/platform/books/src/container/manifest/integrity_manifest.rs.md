<!-- Container / integrity manifest; planned design only, no implementation claimed. -->

# Ownership

This file owns the integrity manifest contract for Books `container/manifest`. The planned target `src/container/manifest/integrity_manifest.rs` appears in the [pinned master](../../../BOOKS-DESIGN.md) at source line 808.

# Does not own

This file does not own organisation authority, identity, role grants, ledger posting, Accounting rules, pricing or replication transport. No protected effect is executed here.

# Invariants

Use approved library interfaces for package integrity and confidentiality; never design new primitives. Verify actual package bytes and scope before reference activation; transport metadata is not verified content. For integrity manifest, consume the approved library/owner interface. Keep package identity and verified-byte status separate from authority, preserve original metadata and reject unsupported editions without weakening protection. Only original scoped Book evidence qualifies history; it cannot enable sync, activate a writer, or change access.

# Integration

~~~text
authorized versioned Book package and approved library interfaces
   ↓
Container / integrity manifest
   ↓
verified package reader and selected importer
~~~

# Scalability

No semantic limit is imposed on eligible integrity manifest work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ContainerUnsupported`, `ScopeMismatch`, `PackageUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `container_edition`, `book_id`, `manifest_revision`, `scope_ref`, `compatibility_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/container/manifest/integrity_manifest.rs, use an isolated fixture for this contract: For integrity manifest, consume the approved library/owner interface. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.

## As built, 2027-01-02

Built in `integrity_manifest.rs`. Tested by `the_record_names_every_segment`.
