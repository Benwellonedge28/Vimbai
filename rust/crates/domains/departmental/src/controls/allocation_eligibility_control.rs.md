<!-- Qualify allocation eligibility control in departmental controls; planned design only, no implementation claimed. -->

# Ownership

This file owns allocation eligibility control administrative evidence status, stable source links and retained decisions in departmental controls.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Reject absent, duplicate or out-of-scope drivers instead of creating equally allocated fallback. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped controls source references
   ↓
Qualify allocation eligibility control in departmental controls
   ↓
Authorized departmental controls reviewer
~~~

# Scalability

Page by the stable allocation eligibility control identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior allocation eligibility control readback state unchanged. Never infer a pass.

# Serialization

Version the boundary fields `claim_id`, `expected_revision`, `policy_revision`, `evidence_refs`, `control_result`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** At Rev176 D136-A, verify the exact allocation eligibility control evidence and independent status. **Authority and disclosure (NotRun).** An appointment ends at 12:00; a queued action at 12:01 has one correctly scoped old approval and a current authorization for another Book. Deny effect, record reasons internally, and do not reveal the unrelated Book. Unchanged cached department listing remains explicitly stale where view is permitted. Export after a revocation is blocked, not an approved file with redacted values mapped to zero.
