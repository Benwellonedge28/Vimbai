<!-- Outstanding operation reference; planned design only, no implementation claimed. -->

# Ownership

This file owns the scoped outstanding operation reference boundary. Retain original operation identities and unresolved owner outcomes without submitting replacements.

# Does not own

This file does not own another domain’s records, credentials, Book membership, bookkeeping or posting rules, money movement, or legal or safety qualification. Only the designated owner can confirm its own outcome.

# Invariants

Retain original operation identities and unresolved owner outcomes without submitting replacements. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence.

# Integration

~~~text
Authorized management changes
   ↓
Outstanding operation reference
   ↓
Departmental handover and operation owners
~~~

# Scalability

No semantic limit is imposed on valid succession records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by effective authority edition and operation identity. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Validate scoped authorization before acquiring a mutation claim and at its conditional commit; do not persist credentials.

# Errors

Use typed outcomes for MissingAuthority / AuthorityExpired / StaleIntent / ScopeDenied. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `plan_ref`, `old_assignment`, `new_assignment`, `interval`, `pending_refs`, `approval_ref`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them. Retain the source edition and the qualification state in distinct fields; never infer qualification from field presence.

# Testing

**Proposed; NotRun.** Exercise a qualified outstanding operation reference record followed by a minimal counterexample violating this rule: Retain original operation identities and unresolved owner outcomes without submitting replacements. Assert changed references only on the allowed branch and no extra owner effects after replay.
