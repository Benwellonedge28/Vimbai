<!-- Qualify unit redemption in pensions member accounts / unitisation; planned design only, no implementation claimed. -->

# Ownership

This file owns unit redemption administrative evidence status, stable source links and retained decisions in pensions member accounts / unitisation.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Record requested redemption and qualified executed result separately; settlement requires Payments evidence. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped member accounts / unitisation source references
   ↓
Qualify unit redemption in pensions member accounts / unitisation
   ↓
Authorized pensions member accounts / unitisation reviewer
~~~

# Scalability

Page by the stable unit redemption identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior unit redemption readback state unchanged. Never infer a pass.

# Serialization

For persisted or transmitted evidence, bind record kind and format version, tenant and Book, immutable operation ID, applicable policy or pension scheme revision, and owner evidence reference. Store secrets by protected reference only. For transient state, use no separate wire or storage format.

# Testing

**Proposed; NotRun.** Original per-file IPX14: Benefit award exists, payment instruction sent, then payment is returned. Expected: Receipt is not final settlement; reopen outstanding balance via distinct returned evidence, and never resend on a new operation blindly. At Rev176 P04, verify the exact unit redemption evidence and independent status. USD1,000 opening assets with zero actual and USD25 expected return, no other flows, remain USD1,000 on the qualified actual basis; missing actual does not establish zero.
