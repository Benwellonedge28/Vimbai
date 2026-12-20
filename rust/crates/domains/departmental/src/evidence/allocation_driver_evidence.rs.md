<!-- Allocation driver evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the scoped allocation driver evidence boundary. Track exact measured quantity, unit, period and population; do not infer completeness from numeric agreement.

# Does not own

This file does not own another domain’s records, credentials, Book membership, bookkeeping or posting rules, money movement, or legal or safety qualification. Only the designated owner can confirm its own outcome.

# Invariants

Track exact measured quantity, unit, period and population; do not infer completeness from numeric agreement. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence.

# Integration

~~~text
Owning records and verification receipts
   ↓
Allocation driver evidence
   ↓
Departmental evidence index
~~~

# Scalability

No semantic limit is imposed on valid evidence records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by effective authority edition and operation identity. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Validate scoped authorization before acquiring a mutation claim and at its conditional commit; do not persist credentials.

# Errors

Use typed outcomes for MissingAuthority / AuthorityExpired / StaleIntent / ScopeDenied. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `evidence_ref`, `issuer_ref`, `owner_revision`, `scope`, `qualification`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them. Retain the source edition and the qualification state in distinct fields; never infer qualification from field presence.

# Testing

**Proposed; NotRun.** Exercise a qualified allocation driver evidence record followed by a minimal counterexample violating this rule: Track exact measured quantity, unit, period and population; do not infer completeness from numeric agreement. Assert changed references only on the allowed branch and no extra owner effects after replay.
