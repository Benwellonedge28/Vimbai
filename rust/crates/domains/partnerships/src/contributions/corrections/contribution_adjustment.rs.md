<!-- Qualify contribution adjustment in partnerships contributions / corrections; planned design only, no implementation claimed. -->

# Ownership

This file owns contribution adjustment administrative evidence status, stable source links and retained decisions in partnerships contributions / corrections.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Link new authorized adjustment to original evidence, leaving past capital receipt immutable. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped contributions / corrections source references
   ↓
Qualify contribution adjustment in partnerships contributions / corrections
   ↓
Authorized partnerships contributions / corrections reviewer
~~~

# Scalability

Page by the stable contribution adjustment identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior contribution adjustment readback state unchanged. Never infer a pass.

# Serialization

Use versioned exact monetary codecs and canonical scope/identity and evidence bindings. Minimize disclosure and never serialize credentials.

# Testing

**Proposed; NotRun.** Original per-file FS78-09: Recognize a USD 200 partner promise after USD 80 proven contribution, USD 20 unverified. Expected: Committed 200, fulfilled 80, remaining 120; no assumed capital posting. FS78-15 (NotRun): Change an agreement or grant term after approval and retry against its old revision. Expected: Require fresh evaluation and approval; no new qualified write under old grant or agreement. At Rev176 P02, verify the exact contribution adjustment evidence and independent status. USD100 committed and USD60 received remain USD100 committed, USD60 proven and USD40 outstanding; a separate USD20 partner loan does not increase capital.
