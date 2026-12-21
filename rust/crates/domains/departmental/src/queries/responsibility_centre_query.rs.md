<!-- Qualify responsibility centre query in departmental queries; planned design only, no implementation claimed. -->

# Ownership

This file owns responsibility centre query administrative evidence, qualification and original identity links in departmental queries.

# Does not own

This file does not own issuance of grants or identity credentials, HR decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative read/evidence qualification only. Require requested centre type and valid period; don't join across organizations by label. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence. Keep responsibility centre query status separate from owner-confirmed effects.

# Integration

~~~text
Qualified scoped queries source references
   ↓
Qualify responsibility centre query in departmental queries
   ↓
Authorized departmental queries reviewer
~~~

# Scalability

Use scope-bound indexed pages against one recorded cut and clearly label incomplete responsibility centre query evidence.

# Determinism

Freeze authoritative scope, effective and recorded dates, evidence version and original operation identity.

# Resource safety

Use safe Rust contracts with explicit budgets; check viewer purpose and redact protected details or foreign records.

# Errors

EvidenceMissing, ScopeConflict or outcome unknown leaves earlier responsibility centre query evidence untouched; never promote to a pass.

# Serialization

Version the boundary fields `request_scope`, `snapshot_revision`, `filter`, `stable_cursor`, `coverage`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** At Rev176 D136-C, prove exactly the responsibility centre query input and qualification status. **Causal delivery and qualified projections (NotRun).** At stable watermark 17, project 10 requested, 7 delivered and 6 accepted. Event 19 arrives before its required predecessor 18: persist but do not advance visible watermark. On permitted resume, after causal prerequisites apply, verify actual coverage and exactly one application. Same-sequence conflicting payload alerts, not replacement. Legacy zero denominator is not a qualified score.
