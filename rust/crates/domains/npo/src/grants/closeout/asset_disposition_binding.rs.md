<!-- Qualify asset disposition binding in npo grants / closeout; planned design only, no implementation claimed. -->

# Ownership

This file owns asset disposition binding administrative evidence status, stable source links and retained decisions in npo grants / closeout.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Compare exact asset disposition and original restrictions; transfer plans cannot clear ownership history. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped grants / closeout source references
   ↓
Qualify asset disposition binding in npo grants / closeout
   ↓
Authorized npo grants / closeout reviewer
~~~

# Scalability

Page by the stable asset disposition binding identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior asset disposition binding readback state unchanged. Never infer a pass.

# Serialization

Use versioned exact monetary codecs and canonical scope/identity and evidence bindings. Minimize disclosure and never serialize credentials.

# Testing

**Proposed; NotRun.** Original per-file FS78-08: Attempt closeout with USD 45 refundable and no settlement evidence. Expected: Remain open; reserve/refund intent is not repayment. FS78-14 (NotRun): Cut over archives with matching totals but mismapped beneficiary/partner references. Expected: Refuse activation and report scoped mapping mismatch; prior archive remains readable. At Rev176 N01, verify the exact asset disposition binding evidence and independent status. A new board edition removes old signing authority. Replaying its old approval against a new edition fails with no fund release or loss of history.
