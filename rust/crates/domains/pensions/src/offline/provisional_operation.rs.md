<!-- Qualify provisional operation in pensions offline; planned design only, no implementation claimed. -->

# Ownership

This file owns provisional operation administrative evidence status, stable source links and retained decisions in pensions offline.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Persist frozen input and original scoped operation identity separately from confirmed deduction or settlement. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped offline source references
   ↓
Qualify provisional operation in pensions offline
   ↓
Authorized pensions offline reviewer
~~~

# Scalability

Page by the stable provisional operation identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior provisional operation readback state unchanged. Never infer a pass.

# Serialization

For persisted or transmitted evidence, bind record kind and format version, tenant and Book, immutable operation ID, applicable policy or pension scheme revision, and owner evidence reference. Store secrets by protected reference only. For transient state, use no separate wire or storage format.

# Testing

**Proposed; NotRun.** Original per-file IPX16: Financial outcome response is lost after approval or allocation was committed. Expected: Recover by original operation identity and owner receipt; report unknown when lookup fails and never duplicate irreversible work. At Rev176 P04, verify the exact provisional operation evidence and independent status. USD1,000 opening assets with zero actual and USD25 expected return, no other flows, remain USD1,000 on the qualified actual basis; missing actual does not establish zero.
