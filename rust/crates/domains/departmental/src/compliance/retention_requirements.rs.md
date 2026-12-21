# Ownership

This file owns the retention requirements contract in Departmental `compliance`. Planned Rust target: `src/compliance/retention_requirements.rs`; repository [design](../../DEPARTMENTAL-DESIGN.md) at pinned source line 3267. This is a design, not an implemented target.

# Does not own

This file does not own another domain’s records, credentials, Book membership, bookkeeping or posting rules, money movement, or legal or safety qualification. Only the designated owner can confirm its own outcome.

# Invariants

Record governing retention schedule, hold and owner; no independent destructive execution. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence.

Store the applicable retention schedule and owner-declared hold independently. A due date never itself authorizes destruction; a hold on one scope must not be silently propagated to unrelated units.

# Integration

```text
Owning jurisdiction, regulatory and assurance sources
   ↓
retention requirements
   ↓
Departmental evidence references
```

Preserve producer-supplied revision and scope; consumers must distinguish observed, authorized, applied and independently confirmed states. No cross-owner effect is inferred from a transport acknowledgement.

# Scalability

No semantic limit is imposed on valid compliance records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by effective authority edition and operation identity. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Validate scoped authorization before acquiring a mutation claim and at its conditional commit; do not persist credentials.

# Errors

Use typed outcomes for MissingAuthority / AuthorityExpired / StaleIntent / ScopeDenied. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `requirement_ref`, `authority`, `edition`, `scope`, `effective_interval`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

File-specific proposed acceptance (NotRun): Present two records under the same schedule, one with a current scoped hold and one without. Identify the second as a candidate for the records owner's review only; preserve the held record and emit no delete action for either.

Shared acceptance context: See [D136-A](../../DEPARTMENTAL-AUTHORITY-COMPATIBILITY-ACCEPTANCE-136.md#d136-a) (NotRun). Assert decision is rejected when the authority edition or approved payload revision changes. Include a targeted mutation of the invariant above and verify unchanged committed state for rejected effects.
