<!-- Qualify assurance scope in compliance assurance; planned design only, no implementation claimed. -->

# Ownership

This file owns assurance scope administrative evidence status, stable source links and retained decisions in compliance assurance.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Compare actual engagement scope against present claim. Never infer broad coverage from one conclusion. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped assurance source references
   ↓
Qualify assurance scope in compliance assurance
   ↓
Authorized compliance assurance reviewer
~~~

# Scalability

Page by the stable assurance scope identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior assurance scope readback state unchanged. Never infer a pass.

# Serialization

For persisted or transmitted evidence, bind record kind and format version, tenant and Book, immutable operation ID, applicable measurement or obligation revision, and owner evidence reference. Store secrets by protected reference only. For transient state, use no separate wire or storage format.

# Testing

**Proposed; NotRun.** Original per-file EC69-08: Unverified observation, internal review, and external independent conclusion are ingested independently. Expected: Only explicit owner-authorized independent conclusion is displayed as assurance, limited to its own scope. At Rev176 T, verify the exact assurance scope evidence and independent status. Given a scoped fixture and a revoked viewer, assert records and metadata are never returned. If the independent evidence provider is absent, report Blocked/NotRun visibly.
