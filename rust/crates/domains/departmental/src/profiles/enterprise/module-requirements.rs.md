# Ownership

This file owns the requirements contract in Departmental `profiles/enterprise`. Planned Rust target: `src/profiles/enterprise/requirements.rs`; repository [design](../../../DEPARTMENTAL-DESIGN.md) at pinned source line 575. This is a design, not an implemented target.

# Does not own

This file does not own another domain’s records, credentials, Book membership, bookkeeping or posting rules, money movement, or legal or safety qualification. Only the designated owner can confirm its own outcome.

# Invariants

Allow matrix responsibility and multiple units; require scoped owner permissions on every entity or Book. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence.

Keep operational and supervisory assignments separately keyed by org unit and effective interval. A second reporting relationship does not expand authority to another Book or entity.

# Integration

```text
Enterprise organization context
   ↓
requirements
   ↓
Departmental profile resolution
```

Preserve producer-supplied revision and scope; consumers must distinguish observed, authorized, applied and independently confirmed states. No cross-owner effect is inferred from a transport acknowledgement.

# Scalability

No semantic limit is imposed on valid profiles/enterprise records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by profile edition, explicit applicability and scope. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Load profile configurations without granting access or applying hidden persisted mutations.

# Errors

Use typed outcomes for UnsupportedProfile / AmbiguousApplicability / InvalidRequirement / ScopeDenied. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `profile_ref`, `authority_ref`, `edition`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

File-specific proposed acceptance (NotRun): Assign one employee to operational unit A and supervisory unit B with identical display labels. Both matrix edges remain distinguishable. Submit a protected action for Book B with only Book A authority and require no protected effect.

Shared acceptance context: See [D136-F](../../../DEPARTMENTAL-AUTHORITY-COMPATIBILITY-ACCEPTANCE-136.md#d136-f) (NotRun). Switch profile while holding identity, scope and authority constant; assert no new rights or history changes. Include a targeted mutation of the invariant above and verify unchanged committed state for rejected effects.
