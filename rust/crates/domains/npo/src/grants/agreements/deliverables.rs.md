<!-- Qualify deliverables in npo grants / agreements; planned design only, no implementation claimed. -->

# Ownership

This file owns deliverables administrative evidence status, stable source links and retained decisions in npo grants / agreements.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Keep deliverable criteria and acceptance receipt distinct from release or settlement. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped grants / agreements source references
   ↓
Qualify deliverables in npo grants / agreements
   ↓
Authorized npo grants / agreements reviewer
~~~

# Scalability

Page by the stable deliverables identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior deliverables readback state unchanged. Never infer a pass.

# Serialization

Use versioned exact monetary codecs and canonical scope/identity and evidence bindings. Minimize disclosure and never serialize credentials.

# Testing

**Proposed; NotRun.** Original per-file FS78-03: Approve an award of USD 500 and request USD 200 with no confirmed funding. Expected: Approved/requested are visible; received stays zero; no external payment is initiated. FS78-08 (NotRun): Attempt closeout with USD 45 refundable and no settlement evidence. Expected: Remain open; reserve/refund intent is not repayment. At Rev176 N01, verify the exact deliverables evidence and independent status. A new board edition removes old signing authority. Replaying its old approval against a new edition fails with no fund release or loss of history.
