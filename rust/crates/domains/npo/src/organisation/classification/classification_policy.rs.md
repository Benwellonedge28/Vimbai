<!-- Qualify classification policy in npo organisation / classification; planned design only, no implementation claimed. -->

# Ownership

This file owns classification policy administrative evidence status, stable source links and retained decisions in npo organisation / classification.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Organisation status and membership do not grant platform permissions or prove jurisdictional status. Require separate delegation and effective version. For classification policy, pin the organisation / classification record, scope and business-effective interval. Unknown or conflicting source evidence remains visible and cannot advance a downstream business state. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped organisation / classification source references
   ↓
Qualify classification policy in npo organisation / classification
   ↓
Authorized npo organisation / classification reviewer
~~~

# Scalability

Page by the stable classification policy identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior classification policy readback state unchanged. Never infer a pass.

# Serialization

Version `organisation_id`, `charter_edition`, `committee_scope`, `approval_ref`, `effective_interval`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At Rev176 N01, verify the exact classification policy evidence and independent status. A new board edition removes old signing authority. Replaying its old approval against a new edition fails with no fund release or loss of history.
