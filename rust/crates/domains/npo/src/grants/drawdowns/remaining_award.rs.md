<!-- Qualify remaining award in npo grants / drawdowns; planned design only, no implementation claimed. -->

# Ownership

This file owns remaining award administrative evidence status, stable source links and retained decisions in npo grants / drawdowns.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Show separate undrawn, committed, received and disputed portions, conserved against exact award revisions. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped grants / drawdowns source references
   ↓
Qualify remaining award in npo grants / drawdowns
   ↓
Authorized npo grants / drawdowns reviewer
~~~

# Scalability

Page by the stable remaining award identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior remaining award readback state unchanged. Never infer a pass.

# Serialization

Use versioned exact monetary codecs and canonical scope/identity and evidence bindings. Minimize disclosure and never serialize credentials.

# Testing

**Proposed; NotRun.** Original per-file FS78-03: Approve an award of USD 500 and request USD 200 with no confirmed funding. Expected: Approved/requested are visible; received stays zero; no external payment is initiated. FS78-04 (NotRun): Replay a USD 200 confirmed drawdown after response loss following commit. Expected: Recover original committed observation and apply it once to received balance. At Rev176 N01, verify the exact remaining award evidence and independent status. A new board edition removes old signing authority. Replaying its old approval against a new edition fails with no fund release or loss of history.
