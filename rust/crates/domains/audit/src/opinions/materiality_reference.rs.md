<!-- Qualify materiality reference in audit opinions; planned design only, no implementation claimed. -->

# Ownership

This file owns materiality reference administrative evidence status, stable source links and retained decisions in audit opinions.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Pin the evidence and review revision. Draft, review, approval, issue and amendment are distinct; an opinion does not itself post, certify untested systems or suppress an unresolved limitation. Materiality reference retains qualified owner, subject, edition, origin, applicable coverage and review result. Evidence known to exist is not automatically sufficient or disclosable. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped opinions source references
   ↓
Qualify materiality reference in audit opinions
   ↓
Authorized audit opinions reviewer
~~~

# Scalability

Page by the stable materiality reference identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior materiality reference readback state unchanged. Never infer a pass.

# Serialization

Version `ConclusionId`, `EngagementRevision`, `LimitationRef`, `ReviewerId`, `ApprovalRef`, `Edition`, `Status`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** At Rev176 M, verify the exact materiality reference evidence and independent status. Approve edition R1, append materially different evidence for R2 and attempt issuance. R1 cannot approve R2; the draft stays blocked until qualified review.
