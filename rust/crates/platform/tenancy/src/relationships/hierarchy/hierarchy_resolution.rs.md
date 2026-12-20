<!-- Relationships / hierarchy resolution; planned design only, no implementation claimed. -->

# Ownership

This file owns the hierarchy resolution contract for Tenancy `relationships/hierarchy`. The planned target `src/relationships/hierarchy/hierarchy_resolution.rs` appears in the [pinned master](../../../TENANCY-DESIGN.md) at source line 540.

# Does not own

This file does not own authentication, Book containers, ledger posting, general policy evaluation, commercial entitlement or replication protocol. No protected effect is executed here.

# Invariants

Record invitation created, opened, accepted and active membership separately. For protected access to organisation-owned Books require active organisation authority; do not upgrade the ordinary legacy Book fallback into protected access. For hierarchy resolution, distinguish duplicate from divergent revision and keep all competing evidenced variants until approved resolution. Incomplete replica views do not imply absence or deletion. Only scoped descriptive evidence and history are in this boundary. It cannot modify permission, role, device, or lifecycle authority.

# Integration

~~~text
current organisation membership and approved Book scope change
   ↓
Relationships / hierarchy resolution
   ↓
access decision consumers and Book registry
~~~

# Scalability

No semantic limit is imposed on eligible hierarchy resolution work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MembershipInactive`, `ReviewRequired`, `OwnershipConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `organisation_id`, `subject_id`, `invitation_state`, `membership_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/relationships/hierarchy/hierarchy_resolution.rs, use an isolated fixture for this contract: For hierarchy resolution, distinguish duplicate from divergent revision and keep all competing evidenced variants until approved resolution. Remove one independently qualifying reference; report unavailable, incomplete, or unknown rather than promoting readiness.
