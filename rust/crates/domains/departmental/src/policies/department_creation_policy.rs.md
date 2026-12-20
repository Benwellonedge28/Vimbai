<!-- Qualify department creation policy in departmental policies; planned design only, no implementation claimed. -->

# Ownership

This file owns department creation policy administrative evidence, qualification and original identity links in departmental policies.

# Does not own

This file does not own issuance of grants or identity credentials, HR decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative read/evidence qualification only. Check scoped identity uniqueness and qualified creator without granting access to new Book. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence. Keep department creation policy status separate from owner-confirmed effects.

# Integration

~~~text
Qualified scoped policies source references
   ↓
Qualify department creation policy in departmental policies
   ↓
Authorized departmental policies reviewer
~~~

# Scalability

Use scope-bound indexed pages against one recorded cut and clearly label incomplete department creation policy evidence.

# Determinism

Freeze authoritative scope, effective and recorded dates, evidence version and original operation identity.

# Resource safety

Use safe Rust contracts with explicit budgets; check viewer purpose and redact protected details or foreign records.

# Errors

EvidenceMissing, ScopeConflict or outcome unknown leaves earlier department creation policy evidence untouched; never promote to a pass.

# Serialization

Version the boundary fields `policy_id`, `edition`, `scope`, `valid_interval`, `decision_ref`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** At Rev176 D136-A, prove exactly the department creation policy input and qualification status. **Authority and disclosure (NotRun).** An appointment ends at 12:00; a queued action at 12:01 has one correctly scoped old approval and a current authorization for another Book. Deny effect, record reasons internally, and do not reveal the unrelated Book. Unchanged cached department listing remains explicitly stale where view is permitted. Export after a revocation is blocked, not an approved file with redacted values mapped to zero.
