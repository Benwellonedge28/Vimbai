<!-- Qualify allocation requirement approval in departmental approvals; planned design only, no implementation claimed. -->

# Ownership

This file owns allocation requirement approval administrative evidence, qualification and original identity links in departmental approvals.

# Does not own

This file does not own issuance of grants or identity credentials, HR decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative read/evidence qualification only. Require approved policy, driver denominator and eligible cost-pool revision. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence. Keep allocation requirement approval status separate from owner-confirmed effects.

# Integration

~~~text
Qualified scoped approvals source references
   ↓
Qualify allocation requirement approval in departmental approvals
   ↓
Authorized departmental approvals reviewer
~~~

# Scalability

Use scope-bound indexed pages against one recorded cut and clearly label incomplete allocation requirement approval evidence.

# Determinism

Freeze authoritative scope, effective and recorded dates, evidence version and original operation identity.

# Resource safety

Use safe Rust contracts with explicit budgets; check viewer purpose and redact protected details or foreign records.

# Errors

EvidenceMissing, ScopeConflict or outcome unknown leaves earlier allocation requirement approval evidence untouched; never promote to a pass.

# Serialization

Version the boundary fields `operation_id`, `intent_revision`, `decision_ref`, `scope`, `decision_state`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** At Rev176 D136-A, prove exactly the allocation requirement approval input and qualification status. **Authority and disclosure (NotRun).** An appointment ends at 12:00; a queued action at 12:01 has one correctly scoped old approval and a current authorization for another Book. Deny effect, record reasons internally, and do not reveal the unrelated Book. Unchanged cached department listing remains explicitly stale where view is permitted. Export after a revocation is blocked, not an approved file with redacted values mapped to zero.
