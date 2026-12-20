<!-- Qualify local member snapshot in pensions offline; planned design only, no implementation claimed. -->

# Ownership

This file owns local member snapshot administrative evidence status, stable source links and retained decisions in pensions offline.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Protect local snapshot under scoped authorisation and freshness, never copy raw restricted proof to unrelated device. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped offline source references
   ↓
Qualify local member snapshot in pensions offline
   ↓
Authorized pensions offline reviewer
~~~

# Scalability

Page by the stable local member snapshot identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior local member snapshot readback state unchanged. Never infer a pass.

# Serialization

For persisted or transmitted evidence, bind record kind and format version, tenant and Book, immutable operation ID, applicable policy or pension scheme revision, and owner evidence reference. Store secrets by protected reference only. For transient state, use no separate wire or storage format.

# Testing

**Proposed; NotRun.** Original per-file IPX08: Claim or benefits case contains restricted evidence and is requested from another Book. Expected: Deny undisclosed content and references, with scoped sanitized audit evidence. Authorized segmented export omits unnecessary material. At Rev176 P04, verify the exact local member snapshot evidence and independent status. USD1,000 opening assets with zero actual and USD25 expected return, no other flows, remain USD1,000 on the qualified actual basis; missing actual does not establish zero.
