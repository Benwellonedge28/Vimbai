<!-- Qualify transfer guard in npo restrictions / enforcement; planned design only, no implementation claimed. -->

# Ownership

This file owns transfer guard administrative evidence status, stable source links and retained decisions in npo restrictions / enforcement.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Keep donor constraints attached to transferred allocation unless explicitly released by authorized owner. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped restrictions / enforcement source references
   ↓
Qualify transfer guard in npo restrictions / enforcement
   ↓
Authorized npo restrictions / enforcement reviewer
~~~

# Scalability

Page by the stable transfer guard identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior transfer guard readback state unchanged. Never infer a pass.

# Serialization

Use versioned exact monetary codecs and canonical scope/identity and evidence bindings. Minimize disclosure and never serialize credentials.

# Testing

**Proposed; NotRun.** Original per-file FS78-06: Use a school-only restricted gift for an unrelated programme with a board approval. Expected: Refuse ineligible expenditure; no fund or journal mutation. FS78-07 (NotRun): Release USD 25 of a USD 100 restriction with exact authorized evidence. Expected: Keep 75 restricted; no source receipt or ledger entry created by release alone. At Rev176 N02, verify the exact transfer guard evidence and independent status. USD100 verified restricted to programme A; USD70 committed leaves USD30 eligible. Concurrent independent USD40 request cannot be fully accepted; programme B sees none available.
