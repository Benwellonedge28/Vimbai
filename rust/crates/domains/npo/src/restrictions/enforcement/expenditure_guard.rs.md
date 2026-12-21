<!-- Qualify expenditure guard in npo restrictions / enforcement; planned design only, no implementation claimed. -->

# Ownership

This file owns expenditure guard administrative evidence status, stable source links and retained decisions in npo restrictions / enforcement.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Require eligible purpose and reservation capability under same activation cut; a policy denial writes no financial effect. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped restrictions / enforcement source references
   ↓
Qualify expenditure guard in npo restrictions / enforcement
   ↓
Authorized npo restrictions / enforcement reviewer
~~~

# Scalability

Page by the stable expenditure guard identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior expenditure guard readback state unchanged. Never infer a pass.

# Serialization

Use versioned exact monetary codecs and canonical scope/identity and evidence bindings. Minimize disclosure and never serialize credentials.

# Testing

**Proposed; NotRun.** Original per-file FS78-05: Attempt two USD 60 reservations from the same USD 100 restricted pocket. Expected: At most one succeeds; remaining 40 and neither request changes actual spend. FS78-06 (NotRun): Use a school-only restricted gift for an unrelated programme with a board approval. Expected: Refuse ineligible expenditure; no fund or journal mutation. At Rev176 N02, verify the exact expenditure guard evidence and independent status. USD100 verified restricted to programme A; USD70 committed leaves USD30 eligible. Concurrent independent USD40 request cannot be fully accepted; programme B sees none available.
