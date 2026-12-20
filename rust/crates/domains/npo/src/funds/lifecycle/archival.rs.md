<!-- Qualify archival in npo funds / lifecycle; planned design only, no implementation claimed. -->

# Ownership

This file owns archival administrative evidence status, stable source links and retained decisions in npo funds / lifecycle.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Archive immutable native totals and canonical relationships; archived funds cannot accept new expenses. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped funds / lifecycle source references
   ↓
Qualify archival in npo funds / lifecycle
   ↓
Authorized npo funds / lifecycle reviewer
~~~

# Scalability

Page by the stable archival identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior archival readback state unchanged. Never infer a pass.

# Serialization

Use versioned exact monetary codecs and canonical scope/identity and evidence bindings. Minimize disclosure and never serialize credentials.

# Testing

**Proposed; NotRun.** Original per-file FS78-14: Cut over archives with matching totals but mismapped beneficiary/partner references. Expected: Refuse activation and report scoped mapping mismatch; prior archive remains readable. At Rev176 N02, verify the exact archival evidence and independent status. USD100 verified restricted to programme A; USD70 committed leaves USD30 eligible. Concurrent independent USD40 request cannot be fully accepted; programme B sees none available.
