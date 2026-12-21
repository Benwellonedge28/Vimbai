<!-- Authority Receipt; planned design only, no implementation claimed. -->

# Ownership

This file owns the authority receipt contract in Departmental `integration/security`. The pinned owner design declares `src/integration/security/authority_receipt.rs` at line 2654.

# Does not own

This file does not own another domain’s records, credentials, Book membership, bookkeeping or posting rules, money movement, or legal or safety qualification. Only the designated owner can confirm its own outcome.

# Invariants

Require valid submitted scope/intent and current applicability before reliance. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence.

# Integration

~~~text
Security owner
   ↓
Authority Receipt
   ↓
Departmental action admission
~~~

# Scalability

No semantic limit is imposed on valid integration/security records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by owning record revision and independently confirmed operation ID. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Use safe ports and bounded owner waits; never hold a lock while waiting for authority. Recover by original command identity.

# Errors

Use typed outcomes for OwnerUnavailable / EvidenceMissing / ScopeMismatch / OutcomeUnknown. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `decision_ref`, `subject_ref`, `operation_ref`, `policy_revision`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** Owner boundaries (NotRun). For a fulfilled internal service of 6 accepted units at USD2.50, produce eligible draft USD15.00 only. Accounting approval plus a draft journal is not posting. Approved stock request, dispatch, physical acceptance, Costing aggregation and financial commitment each require their own evidence. Supplying correct numbers from a different Book cannot qualify. In the authority receipt projection verify: Require valid submitted scope/intent and current applicability before reliance. No owner state changes when inspecting the result.
