<!-- Underwriting Departments; planned design only, no implementation claimed. -->

# Ownership

This file owns the underwriting departments contract in Departmental `sector_profiles/insurance`. The pinned owner design declares `src/sector_profiles/insurance/underwriting_departments.rs` at line 2424.

# Does not own

This file does not own another domain’s records, credentials, Book membership, bookkeeping or posting rules, money movement, or legal or safety qualification. Only the designated owner can confirm its own outcome.

# Invariants

Record applicable mandate and role isolation without evaluating risk or creating contracts. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence.

# Integration

~~~text
Insurance organizational register
   ↓
Underwriting Departments
   ↓
Departmental profile resolution
~~~

# Scalability

No semantic limit is imposed on valid sector profiles/insurance records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by profile edition, explicit applicability and scope. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Load profile configurations without granting access or applying hidden persisted mutations.

# Errors

Use typed outcomes for UnsupportedProfile / AmbiguousApplicability / InvalidRequirement / ScopeDenied. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `profile_ref`, `function_ref`, `authority_ref`, `edition`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** Profile independence (NotRun). Change a department from a small-organization profile to enterprise-style administration; verify same IDs, Book history, HR assignments and permission outcomes. Test an unauthorized attempt under each applicable profile; no added grant or change to financial state. Cross-organization profile similarity does not identify legal entity. In the underwriting departments projection verify: Record applicable mandate and role isolation without evaluating risk or creating contracts. No owner state changes when inspecting the result.
