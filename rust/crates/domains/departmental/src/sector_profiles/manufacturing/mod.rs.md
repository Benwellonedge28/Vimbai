<!-- Src Sector Profiles Manufacturing module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named manufacturing module interfaces, including `production_departments.rs`, `responsibility_requirements.rs`, `service_departments.rs`. The pinned owner design declares `src/sector_profiles/manufacturing/mod.rs` at line 2384.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Expose the declared sibling contracts (`production_departments`, `responsibility_requirements`, `service_departments`) under one family boundary. Loading this module changes no business state; effects belong to the individual command contracts. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence. Expose each previously verified child interface only in its declared role: `production_departments.rs`, `responsibility_requirements.rs`, `service_departments.rs`. Importing the group dispatches no work.

# Integration

~~~text
Civilian organizational records
   ↓
Src Sector Profiles Manufacturing module boundary
   ↓
Departmental profile resolution
~~~

# Scalability

No semantic limit is imposed on valid sector profiles/manufacturing records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by profile edition, explicit applicability and scope. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Load profile configurations without granting access or applying hidden persisted mutations.

# Errors

Use typed outcomes for UnsupportedProfile / AmbiguousApplicability / InvalidRequirement / ScopeDenied. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `profile_ref`, `unit_ref`, `authority_ref`, `edition`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** Profile independence (NotRun). Change a department from a small-organization profile to enterprise-style administration; verify same IDs, Book history, HR assignments and permission outcomes. Test an unauthorized attempt under each applicable profile; no added grant or change to financial state. Cross-organization profile similarity does not identify legal entity. In a synthetic composition fixture, import each previously qualified child (`production_departments.rs`, `responsibility_requirements.rs`, `service_departments.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
