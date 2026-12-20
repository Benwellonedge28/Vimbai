<!-- Qualify unit allocation in pensions member accounts / unitisation; planned design only, no implementation claimed. -->

# Ownership

This file owns unit allocation administrative evidence status, stable source links and retained decisions in pensions member accounts / unitisation.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Conserve exact assigned units using applicable pricing and explicit residual handling; no receipt means no confirmed allocation. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped member accounts / unitisation source references
   ↓
Qualify unit allocation in pensions member accounts / unitisation
   ↓
Authorized pensions member accounts / unitisation reviewer
~~~

# Scalability

Page by the stable unit allocation identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior unit allocation readback state unchanged. Never infer a pass.

# Serialization

For persisted or transmitted evidence, bind record kind and format version, tenant and Book, immutable operation ID, applicable policy or pension scheme revision, and owner evidence reference. Store secrets by protected reference only. For transient state, use no separate wire or storage format.

# Testing

**Proposed; NotRun.** Original per-file IPX09: Payroll deducts USD100; fund verifies only USD80 remitted. Expected: Preserve USD100 deducted, USD80 received, USD20 unmatched. Member allocation cannot total USD100 absent other verified funds. At Rev176 P04, verify the exact unit allocation evidence and independent status. USD1,000 opening assets with zero actual and USD25 expected return, no other flows, remain USD1,000 on the qualified actual basis; missing actual does not establish zero.
