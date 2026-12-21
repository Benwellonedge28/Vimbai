<!-- Qualify agreement period in npo grants / agreements; planned design only, no implementation claimed. -->

# Ownership

This file owns agreement period administrative evidence status, stable source links and retained decisions in npo grants / agreements.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Pin eligibility dates and effective amendments; reject out-of-window expenses unless separately authorized. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped grants / agreements source references
   ↓
Qualify agreement period in npo grants / agreements
   ↓
Authorized npo grants / agreements reviewer
~~~

# Scalability

Page by the stable agreement period identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior agreement period readback state unchanged. Never infer a pass.

# Serialization

Use versioned exact monetary codecs and canonical scope/identity and evidence bindings. Minimize disclosure and never serialize credentials.

# Testing

**Proposed; NotRun.** Original per-file FS78-15: Change an agreement or grant term after approval and retry against its old revision. Expected: Require fresh evaluation and approval; no new qualified write under old grant or agreement. At Rev176 N01, verify the exact agreement period evidence and independent status. A new board edition removes old signing authority. Replaying its old approval against a new edition fails with no fund release or loss of history.
