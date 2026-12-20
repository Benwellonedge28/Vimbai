<!-- Qualify pledge confirmation in npo pledges; planned design only, no implementation claimed. -->

# Ownership

This file owns pledge confirmation administrative evidence status, stable source links and retained decisions in npo pledges.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Confirm acceptance of promise terms, not effectiveness of financial receipt. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped pledges source references
   ↓
Qualify pledge confirmation in npo pledges
   ↓
Authorized npo pledges reviewer
~~~

# Scalability

Page by the stable pledge confirmation identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior pledge confirmation readback state unchanged. Never infer a pass.

# Serialization

Use versioned exact monetary codecs and canonical scope/identity and evidence bindings. Minimize disclosure and never serialize credentials.

# Testing

**Proposed; NotRun.** Original per-file FS78-01: Record a scheduled USD 100 pledge with no receipt. Expected: Expected 100; confirmed receipts 0; no paid receipt or journal. At Rev176 N03, verify the exact pledge confirmation evidence and independent status. A USD100 pledge becomes due with no receipt; qualified route issues nothing. USD30 confirmed produces at most one receipt for USD30 and keeps USD70 open.
