<!-- Qualify adjustment in npo funds / movements; planned design only, no implementation claimed. -->

# Ownership

This file owns adjustment administrative evidence status, stable source links and retained decisions in npo funds / movements.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Link approved correction to original revision with new owner evidence rather than replacing historical totals. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped funds / movements source references
   ↓
Qualify adjustment in npo funds / movements
   ↓
Authorized npo funds / movements reviewer
~~~

# Scalability

Page by the stable adjustment identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior adjustment readback state unchanged. Never infer a pass.

# Serialization

Use versioned exact monetary codecs and canonical scope/identity and evidence bindings. Minimize disclosure and never serialize credentials.

# Testing

**Proposed; NotRun.** Original per-file FS78-14: Cut over archives with matching totals but mismapped beneficiary/partner references. Expected: Refuse activation and report scoped mapping mismatch; prior archive remains readable. FS78-16 (NotRun): Prepare a report when one Accounting receipt is missing and one ledger value is proven zero. Expected: Report partial coverage and distinguish missing from measured zero; no release of protected identities. At Rev176 N02, verify the exact adjustment evidence and independent status. USD100 verified restricted to programme A; USD70 committed leaves USD30 eligible. Concurrent independent USD40 request cannot be fully accepted; programme B sees none available.
