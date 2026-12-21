<!-- Tax Requirement Reference; planned design only, no implementation claimed. -->

# Ownership

This file owns the tax requirement reference contract in Departmental `compliance`. The pinned owner design declares `src/compliance/tax_requirement_reference.rs` at line 3264.

# Does not own

This file does not own another domain’s records, credentials, Book membership, bookkeeping or posting rules, money movement, or legal or safety qualification. Only the designated owner can confirm its own outcome.

# Invariants

Carry Taxation owner result with date and applicability, not independent tax advice. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence.

# Integration

~~~text
Owning jurisdiction, regulatory and assurance sources
   ↓
Tax Requirement Reference
   ↓
Departmental evidence references
~~~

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

**Proposed; NotRun.** Authority and disclosure (NotRun). An appointment ends at 12:00; a queued action at 12:01 has one correctly scoped old approval and a current authorization for another Book. Deny effect, record reasons internally, and do not reveal the unrelated Book. Unchanged cached department listing remains explicitly stale where view is permitted. Export after a revocation is blocked, not an approved file with redacted values mapped to zero. File-specific assertion: Carry Taxation owner result with date and applicability, not independent tax advice. Use synthetic typed records only; verify no owner mutation is inferred from this result.
