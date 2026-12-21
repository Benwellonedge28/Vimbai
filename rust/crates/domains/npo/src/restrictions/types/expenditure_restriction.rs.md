<!-- Qualify expenditure restriction in npo restrictions / types; planned design only, no implementation claimed. -->

# Ownership

This file owns expenditure restriction administrative evidence status, stable source links and retained decisions in npo restrictions / types.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Match versioned cost policy and reject ineligible category rather than reclassifying it silently. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped restrictions / types source references
   ↓
Qualify expenditure restriction in npo restrictions / types
   ↓
Authorized npo restrictions / types reviewer
~~~

# Scalability

Page by the stable expenditure restriction identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior expenditure restriction readback state unchanged. Never infer a pass.

# Serialization

Use versioned exact monetary codecs and canonical scope/identity and evidence bindings. Minimize disclosure and never serialize credentials.

# Testing

**Proposed; NotRun.** Original per-file FS78-06: Use a school-only restricted gift for an unrelated programme with a board approval. Expected: Refuse ineligible expenditure; no fund or journal mutation. At Rev176 N02, verify the exact expenditure restriction evidence and independent status. USD100 verified restricted to programme A; USD70 committed leaves USD30 eligible. Concurrent independent USD40 request cannot be fully accepted; programme B sees none available.
