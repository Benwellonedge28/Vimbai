<!-- Src Sector Profiles module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named sector profiles module interfaces, including `applicability.rs`, `profile_registry.rs`, `profile_requirements.rs`, `verification.rs`. The pinned owner design declares `src/sector_profiles/mod.rs` at line 2379.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Expose the declared sibling contracts (`applicability`, `profile_registry`, `profile_requirements`, `verification`) under one family boundary. Loading this module changes no business state; effects belong to the individual command contracts. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence. Expose each previously verified child interface only in its declared role: `applicability.rs`, `profile_registry.rs`, `profile_requirements.rs`, `verification.rs`. Importing the group dispatches no work.

# Integration

~~~text
Owned sector metadata and authority policy
   ↓
Src Sector Profiles module boundary
   ↓
Departmental profile compiler
~~~

# Scalability

No semantic limit is imposed on valid sector profiles records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by profile edition, explicit applicability and scope. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Load profile configurations without granting access or applying hidden persisted mutations.

# Errors

Use typed outcomes for UnsupportedProfile / AmbiguousApplicability / InvalidRequirement / ScopeDenied. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `profile_ref`, `edition`, `applicability`, `authority_ref`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** Profile independence (NotRun). Change a department from a small-organization profile to enterprise-style administration; verify same IDs, Book history, HR assignments and permission outcomes. Test an unauthorized attempt under each applicable profile; no added grant or change to financial state. Cross-organization profile similarity does not identify legal entity. In a synthetic composition fixture, import each previously qualified child (`applicability.rs`, `profile_registry.rs`, `profile_requirements.rs`, `verification.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
