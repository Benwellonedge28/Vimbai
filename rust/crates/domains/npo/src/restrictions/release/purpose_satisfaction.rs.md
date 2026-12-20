<!-- Qualify purpose satisfaction in npo restrictions / release; planned design only, no implementation claimed. -->

# Ownership

This file owns purpose satisfaction administrative evidence status, stable source links and retained decisions in npo restrictions / release.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Accept exact qualified completion for the released portion, not completion of a loosely linked activity. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped restrictions / release source references
   ↓
Qualify purpose satisfaction in npo restrictions / release
   ↓
Authorized npo restrictions / release reviewer
~~~

# Scalability

Page by the stable purpose satisfaction identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior purpose satisfaction readback state unchanged. Never infer a pass.

# Serialization

Use versioned exact monetary codecs and canonical scope/identity and evidence bindings. Minimize disclosure and never serialize credentials.

# Testing

**Proposed; NotRun.** Original per-file FS78-07: Release USD 25 of a USD 100 restriction with exact authorized evidence. Expected: Keep 75 restricted; no source receipt or ledger entry created by release alone. At Rev176 N02, verify the exact purpose satisfaction evidence and independent status. USD100 verified restricted to programme A; USD70 committed leaves USD30 eligible. Concurrent independent USD40 request cannot be fully accepted; programme B sees none available.
