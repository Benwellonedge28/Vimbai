# Ownership

This file owns the security evidence contract in Departmental `security`. Planned Rust target: `src/security/security_evidence.rs`; repository [design](../../DEPARTMENTAL-DESIGN.md) at pinned line 3221. This is a design, not an implemented target.

Exact owning design pin: [rust/crates/domains/departmental/DEPARTMENTAL-DESIGN.md:3221](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/departmental/DEPARTMENTAL-DESIGN.md#L3221).

# Does not own

This file does not own another domain’s records, credentials, Book membership, bookkeeping or posting rules, money movement, or legal or safety qualification. Only the designated owner can confirm its own outcome.

# Invariants

Retain opaque owner decision and reference with minimized disclosure, not credentials. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence.

**File-specific invariant:** A department administrative report retains an opaque separately supplied review reference and the exact scope/edition metadata; no credentials or authority decisions.

# Integration

```text
Security and Access Control decision ports
   ↓
security evidence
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

**File-specific proposed acceptance (NotRun):** Department D1 report has review ref R, D2 report same name lacks review. Reader exposes R only on D1; D2 unresolved with no effect.

Original acceptance trace: `rust/crates/domains/departmental/DEPARTMENTAL-AUTHORITY-COMPATIBILITY-ACCEPTANCE-136.md#d136-a`. This is design qualification only; execution and owner acceptance remain NotRun.
