<!-- Qualify expected revision in pensions concurrency; planned design only, no implementation claimed. -->

# Ownership

This file owns expected revision administrative evidence status, stable source links and retained decisions in pensions concurrency.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Compare the member entitlement and scheme revision at mutation boundary, not just when preview was computed. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped concurrency source references
   ↓
Qualify expected revision in pensions concurrency
   ↓
Authorized pensions concurrency reviewer
~~~

# Scalability

Page by the stable expected revision identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior expected revision readback state unchanged. Never infer a pass.

# Serialization

For persisted or transmitted evidence, bind record kind and format version, tenant and Book, immutable operation ID, applicable policy or pension scheme revision, and owner evidence reference. Store secrets by protected reference only. For transient state, use no separate wire or storage format.

# Testing

**Proposed; NotRun.** Original per-file IPX13: Transfer approved for USD500; one side reports dispatch while receiving scheme has not confirmed. Expected: Keep transfer unconfirmed, preserve rights under governing policy, resolve by original operation and both statements before finalizing. At Rev176 P04, verify the exact expected revision evidence and independent status. USD1,000 opening assets with zero actual and USD25 expected return, no other flows, remain USD1,000 on the qualified actual basis; missing actual does not establish zero.
