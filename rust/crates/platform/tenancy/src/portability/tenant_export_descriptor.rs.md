<!-- Tenant Export Descriptor; planned design only, no implementation claimed. -->

# Ownership

This file owns the tenant export descriptor contract for Tenancy `portability`. The pinned owner design declares `src/portability/tenant_export_descriptor.rs` at line 1232.

# Does not own

This file does not own authentication, Book containers, ledger posting, general policy evaluation, commercial entitlement or replication protocol.

# Invariants

Persist original authority affiliations and effective intervals for replay. Restoring tenant data does not restore access or auto-activate writers; partial migrations remain staged. For tenant export descriptor, pin current role, scope, decision edition and effective interval. Attachments, invitations and restored historical rows can never create new authority; deny outcomes disclose no private metadata.

# Integration

~~~text
legacy crosswalk and original scoped operation evidence
   ↓
Tenant Export Descriptor
   ↓
Tenancy lifecycle and migration owners
~~~

# Scalability

No semantic limit is imposed on eligible tenant export descriptor work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrosswalkMismatch`, `StaleWriter`, `CommitUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `target_id`, `writer_epoch`, `original_operation_id`, `checkpoint`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. After a lost revision reply, original ID lookup returns the applied lifecycle revision once. A snapshot with swapped memberships is blocked even if row totals agree. For the tenant export descriptor boundary, assert the named invariant without changing owner state; record missing coverage separately.
