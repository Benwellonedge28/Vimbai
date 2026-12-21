<!-- Qualify dissolution binding in npo organisation / lifecycle; planned design only, no implementation claimed. -->

# Ownership

This file owns dissolution binding administrative evidence status, stable source links and retained decisions in npo organisation / lifecycle.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Organisation status and membership do not grant platform permissions or prove jurisdictional status. Require separate delegation and effective version. For dissolution binding, record authority, basis, effective interval and edition; a proposal or superseded approval does not change rights, disclosure or financial state. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped organisation / lifecycle source references
   ↓
Qualify dissolution binding in npo organisation / lifecycle
   ↓
Authorized npo organisation / lifecycle reviewer
~~~

# Scalability

Page by the stable dissolution binding identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior dissolution binding readback state unchanged. Never infer a pass.

# Serialization

Version `organisation_id`, `charter_edition`, `committee_scope`, `approval_ref`, `effective_interval`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At Rev176 N01, verify the exact dissolution binding evidence and independent status. A new board edition removes old signing authority. Replaying its old approval against a new edition fails with no fund release or loss of history.
