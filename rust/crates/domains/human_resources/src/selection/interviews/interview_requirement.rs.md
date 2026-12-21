<!-- Qualify interview requirement in human resources selection / interviews; planned design only, no implementation claimed. -->

# Ownership

This file owns interview requirement administrative evidence status, stable source links and retained decisions in human resources selection / interviews.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Keep submitted application, selection review, authorized offer, offer acceptance and actual employment start separate. Treat background checks and references as scoped verified evidence only. No automated hiring, ranking for adverse selection, external outreach or access grants. Carry interview requirement as an explicit scoped element of the selection / interviews contract. Retain declared source and distinction between requested, approved, accepted and incomplete. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped selection / interviews source references
   ↓
Qualify interview requirement in human resources selection / interviews
   ↓
Authorized human resources selection / interviews reviewer
~~~

# Scalability

Page by the stable interview requirement identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior interview requirement readback state unchanged. Never infer a pass.

# Serialization

Version `CandidateId`, `ApplicationId`, `Scope`, `DecisionRef`, `EffectiveStart`, `ConsentOrPolicyRef`, `SourceRevision`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** At Rev176 B, verify the exact interview requirement evidence and independent status. An offer is accepted before its start date; the application can advance but no active job, pay line or Book access is created. An unauthorized reviewer cannot see private references.
