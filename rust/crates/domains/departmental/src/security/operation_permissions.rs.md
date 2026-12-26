# Ownership

This file owns the operation permissions contract in Departmental `security`. Planned Rust target: `src/security/operation_permissions.rs`; repository [design](../../DEPARTMENTAL-DESIGN.md) at pinned line 3208. This is a design, not an implemented target.

Exact owning design pin: [rust/crates/domains/departmental/DEPARTMENTAL-DESIGN.md:3208](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/departmental/DEPARTMENTAL-DESIGN.md#L3208).

# Does not own

This file does not own another domain’s records, credentials, Book membership, bookkeeping or posting rules, money movement, or legal or safety qualification. Only the designated owner can confirm its own outcome.

# Invariants

Pass operation kind, scope and expected revision to authority decision; unknown defaults to no effect. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence.

**File-specific invariant:** External ordinary department work-report review reference binds exact report/action edition and scope, not permission or actual action.

# Integration

```text
Security and Access Control decision ports
   ↓
operation permissions
   ↓
Departmental authorization boundary
```

Preserve producer-supplied revision and scope; consumers must distinguish observed, authorized, applied and independently confirmed states. No cross-owner effect is inferred from a transport acknowledgement.

# Scalability

No semantic limit is imposed on valid security records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by effective authority edition and operation identity. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Validate scoped authorization before acquiring a mutation claim and at its conditional commit; do not persist credentials.

# Errors

Use typed outcomes for MissingAuthority / AuthorityExpired / StaleIntent / ScopeDenied. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `subject_ref`, `operation_ref`, `scope`, `decision_ref`, `authority_revision`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

See [D136-A](../../DEPARTMENTAL-AUTHORITY-COMPATIBILITY-ACCEPTANCE-136.md#d136-a) (NotRun). Assert decision is rejected when the authority edition or approved payload revision changes. Include a targeted mutation of the invariant above and verify unchanged committed state for rejected effects.

**File-specific proposed acceptance (NotRun):** Office department D@1 reviewed, D@2 amended. Reader retains D@1 review history and D@2 unresolved without access/operation.

Original acceptance trace: `rust/crates/domains/departmental/DEPARTMENTAL-AUTHORITY-COMPATIBILITY-ACCEPTANCE-136.md#d136-a`. This is design qualification only; execution and owner acceptance remain NotRun.
