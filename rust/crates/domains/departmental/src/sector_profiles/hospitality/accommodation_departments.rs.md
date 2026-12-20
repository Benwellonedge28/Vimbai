<!-- Accommodation Departments; planned design only, no implementation claimed. -->

# Ownership

This file owns the accommodation departments contract in Departmental `sector_profiles/hospitality`. The pinned owner design declares `src/sector_profiles/hospitality/accommodation_departments.rs` at line 2437.

# Does not own

This file does not own another domain’s records, credentials, Book membership, bookkeeping or posting rules, money movement, or legal or safety qualification. Only the designated owner can confirm its own outcome.

# Invariants

Map property-level responsibility without overriding bookings or guest access. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence.

# Integration

~~~text
Hospitality organizational register
   ↓
Accommodation Departments
   ↓
Departmental profile resolution
~~~

# Scalability

No semantic limit is imposed on valid sector profiles/hospitality records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by profile edition, explicit applicability and scope. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Load profile configurations without granting access or applying hidden persisted mutations.

# Errors

Use typed outcomes for UnsupportedProfile / AmbiguousApplicability / InvalidRequirement / ScopeDenied. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `profile_ref`, `unit_ref`, `service_ref`, `edition`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** Profile independence (NotRun). Change a department from a small-organization profile to enterprise-style administration; verify same IDs, Book history, HR assignments and permission outcomes. Test an unauthorized attempt under each applicable profile; no added grant or change to financial state. Cross-organization profile similarity does not identify legal entity. In the accommodation departments projection verify: Map property-level responsibility without overriding bookings or guest access. No owner state changes when inspecting the result.
