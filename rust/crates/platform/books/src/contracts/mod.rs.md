<!-- Src Contracts composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src contracts module surface and declared child composition, including `authorization_provider.rs`, `book_repository.rs`, `component_provider.rs`, `content_provider.rs`, `document_provider.rs`, `entitlement_provider.rs`, `event_provider.rs`, `identity_provider.rs`, `ledger_provider.rs`, `resource_provider.rs`, `snapshot_provider.rs`, `storage_provider.rs`, `synchronisation_provider.rs`, `tenancy_provider.rs`, `transaction.rs`, `verification_provider.rs`. The pinned owner design declares `src/contracts/mod.rs` at line 391.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Use approved library interfaces for package integrity and confidentiality; never design new primitives. Verify actual package bytes and scope before reference activation; transport metadata is not verified content. Expose only these mapped local interfaces: `authorization_provider.rs`, `book_repository.rs`, `component_provider.rs`, `content_provider.rs`, `document_provider.rs`, `encryption_provider.rs`, `entitlement_provider.rs`, `event_provider.rs`, `identity_provider.rs`, `key_provider.rs`, `ledger_provider.rs`, `resource_provider.rs`, `signing_provider.rs`, `snapshot_provider.rs`, `storage_provider.rs`, `synchronisation_provider.rs`, `tenancy_provider.rs`, `transaction.rs`, `verification_provider.rs`. Importing the module changes no authority or durable state. Keep the previously verified interfaces `authorization_provider.rs`, `book_repository.rs`, `component_provider.rs`, `content_provider.rs`, `document_provider.rs`, `entitlement_provider.rs`, `event_provider.rs`, `identity_provider.rs`, `ledger_provider.rs`, `resource_provider.rs`, `snapshot_provider.rs`, `storage_provider.rs`, `synchronisation_provider.rs`, `tenancy_provider.rs`, `transaction.rs`, `verification_provider.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
authorized versioned Book package and approved library interfaces
   ↓
Src Contracts composition boundary
   ↓
verified package reader and selected importer
~~~

# Scalability

No semantic limit is imposed on eligible contracts module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ContainerUnsupported`, `ScopeMismatch`, `PackageUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `container_edition`, `book_id`, `manifest_revision`, `scope_ref`, `compatibility_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An archive metadata match with incomplete package bytes is refused without partial import or granting access. Exercise the composition with the verified neighboring interfaces `authorization_provider.rs`, `book_repository.rs`, `component_provider.rs`, `content_provider.rs`, `document_provider.rs`, `entitlement_provider.rs`, `event_provider.rs`, `identity_provider.rs`, `ledger_provider.rs`, `resource_provider.rs`, `snapshot_provider.rs`, `storage_provider.rs`, `synchronisation_provider.rs`, `tenancy_provider.rs`, `transaction.rs`, `verification_provider.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.

## As built, 2027-01-02

Built in `mod.rs`. Tested by `an_answer_for_another_edition_does_not_qualify`.
