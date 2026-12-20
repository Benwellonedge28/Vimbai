<!-- Qualify opening balance binding in npo funds / balances; planned design only, no implementation claimed. -->

# Ownership

This file owns opening balance binding administrative evidence status, stable source links and retained decisions in npo funds / balances.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Bind Accounting cut and currency for opening; same balance with wrong mapped fund is invalid. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped funds / balances source references
   ↓
Qualify opening balance binding in npo funds / balances
   ↓
Authorized npo funds / balances reviewer
~~~

# Scalability

Page by the stable opening balance binding identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior opening balance binding readback state unchanged. Never infer a pass.

# Serialization

Use versioned exact monetary codecs and canonical scope/identity and evidence bindings. Minimize disclosure and never serialize credentials.

# Testing

**Proposed; NotRun.** Original per-file FS78-14: Cut over archives with matching totals but mismapped beneficiary/partner references. Expected: Refuse activation and report scoped mapping mismatch; prior archive remains readable. FS78-16 (NotRun): Prepare a report when one Accounting receipt is missing and one ledger value is proven zero. Expected: Report partial coverage and distinguish missing from measured zero; no release of protected identities. At Rev176 N02, verify the exact opening balance binding evidence and independent status. USD100 verified restricted to programme A; USD70 committed leaves USD30 eligible. Concurrent independent USD40 request cannot be fully accepted; programme B sees none available.
