<!-- Qualify contribution allocation in pensions member accounts / allocation; planned design only, no implementation claimed. -->

# Ownership

This file owns contribution allocation administrative evidence status, stable source links and retained decisions in pensions member accounts / allocation.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Apply only qualified funding and exact receipt relation to member account with deduplication. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped member accounts / allocation source references
   ↓
Qualify contribution allocation in pensions member accounts / allocation
   ↓
Authorized pensions member accounts / allocation reviewer
~~~

# Scalability

Page by the stable contribution allocation identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior contribution allocation readback state unchanged. Never infer a pass.

# Serialization

For persisted or transmitted evidence, bind record kind and format version, tenant and Book, immutable operation ID, applicable policy or pension scheme revision, and owner evidence reference. Store secrets by protected reference only. For transient state, use no separate wire or storage format.

# Testing

**Proposed; NotRun.** Original per-file IPX09: Payroll deducts USD100; fund verifies only USD80 remitted. Expected: Preserve USD100 deducted, USD80 received, USD20 unmatched. Member allocation cannot total USD100 absent other verified funds. At Rev176 P02, verify the exact contribution allocation evidence and independent status. USD100 deducted and USD80 confirmed by fund leaves USD20 outstanding; apply USD80 once to the right member and leave any unallocated money visible.
