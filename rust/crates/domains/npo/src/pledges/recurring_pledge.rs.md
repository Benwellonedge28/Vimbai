<!-- Qualify recurring pledge in npo pledges; planned design only, no implementation claimed. -->

# Ownership

This file owns recurring pledge administrative evidence status, stable source links and retained decisions in npo pledges.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Replay same occurrence without generating a new fulfilled donation; amendments affect future schedule only. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped pledges source references
   ↓
Qualify recurring pledge in npo pledges
   ↓
Authorized npo pledges reviewer
~~~

# Scalability

Page by the stable recurring pledge identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior recurring pledge readback state unchanged. Never infer a pass.

# Serialization

Use versioned exact monetary codecs and canonical scope/identity and evidence bindings. Minimize disclosure and never serialize credentials.

# Testing

**Proposed; NotRun.** Original per-file FS78-01: Record a scheduled USD 100 pledge with no receipt. Expected: Expected 100; confirmed receipts 0; no paid receipt or journal. At Rev176 N03, verify the exact recurring pledge evidence and independent status. A USD100 pledge becomes due with no receipt; qualified route issues nothing. USD30 confirmed produces at most one receipt for USD30 and keeps USD70 open.
