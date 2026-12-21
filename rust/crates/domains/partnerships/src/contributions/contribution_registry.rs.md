<!-- Qualify contribution registry in partnerships contributions; planned design only, no implementation claimed. -->

# Ownership

This file owns contribution registry administrative evidence status, stable source links and retained decisions in partnerships contributions.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Index commitments and confirmed applications separately by stable scoped source ID. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped contributions source references
   ↓
Qualify contribution registry in partnerships contributions
   ↓
Authorized partnerships contributions reviewer
~~~

# Scalability

Page by the stable contribution registry identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior contribution registry readback state unchanged. Never infer a pass.

# Serialization

Use versioned exact monetary codecs and canonical scope/identity and evidence bindings. Minimize disclosure and never serialize credentials.

# Testing

**Proposed; NotRun.** Original per-file FS78-09: Recognize a USD 200 partner promise after USD 80 proven contribution, USD 20 unverified. Expected: Committed 200, fulfilled 80, remaining 120; no assumed capital posting. FS78-11 (NotRun): Double-submit same USD 120 settlement under an equivalent original operation or different claim. Expected: Replay once for identical operation; reject economic evidence reuse across claims. At Rev176 P02, verify the exact contribution registry evidence and independent status. USD100 committed and USD60 received remain USD100 committed, USD60 proven and USD40 outstanding; a separate USD20 partner loan does not increase capital.
