<!-- Qualify recognition binding in npo pledges; planned design only, no implementation claimed. -->

# Ownership

This file owns recognition binding administrative evidence status, stable source links and retained decisions in npo pledges.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Send Accounting qualified facts and their status, never classify unconfirmed receipt as posted. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped pledges source references
   ↓
Qualify recognition binding in npo pledges
   ↓
Authorized npo pledges reviewer
~~~

# Scalability

Page by the stable recognition binding identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior recognition binding readback state unchanged. Never infer a pass.

# Serialization

Use versioned exact monetary codecs and canonical scope/identity and evidence bindings. Minimize disclosure and never serialize credentials.

# Testing

**Proposed; NotRun.** Original per-file FS78-01: Record a scheduled USD 100 pledge with no receipt. Expected: Expected 100; confirmed receipts 0; no paid receipt or journal. FS78-02 (NotRun): Apply distinct confirmed receipts USD 30 and USD 20 to a USD 100 pledge, then replay the first. Expected: Fulfilled 50, outstanding 50; both receipts retained once. At Rev176 N03, verify the exact recognition binding evidence and independent status. A USD100 pledge becomes due with no receipt; qualified route issues nothing. USD30 confirmed produces at most one receipt for USD30 and keeps USD70 open.
