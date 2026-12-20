<!-- Qualify drawdown eligibility in npo grants / drawdowns; planned design only, no implementation claimed. -->

# Ownership

This file owns drawdown eligibility administrative evidence status, stable source links and retained decisions in npo grants / drawdowns.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Require applicable terms and condition receipts and return reason codes for unknown coverage. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped grants / drawdowns source references
   ↓
Qualify drawdown eligibility in npo grants / drawdowns
   ↓
Authorized npo grants / drawdowns reviewer
~~~

# Scalability

Page by the stable drawdown eligibility identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior drawdown eligibility readback state unchanged. Never infer a pass.

# Serialization

Use versioned exact monetary codecs and canonical scope/identity and evidence bindings. Minimize disclosure and never serialize credentials.

# Testing

**Proposed; NotRun.** Original per-file FS78-03: Approve an award of USD 500 and request USD 200 with no confirmed funding. Expected: Approved/requested are visible; received stays zero; no external payment is initiated. FS78-15 (NotRun): Change an agreement or grant term after approval and retry against its old revision. Expected: Require fresh evaluation and approval; no new qualified write under old grant or agreement. At Rev176 N01, verify the exact drawdown eligibility evidence and independent status. A new board edition removes old signing authority. Replaying its old approval against a new edition fails with no fund release or loss of history.
