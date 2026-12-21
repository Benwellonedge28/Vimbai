<!-- Qualify write off request in pensions contributions / arrears; planned design only, no implementation claimed. -->

# Ownership

This file owns write off request administrative evidence status, stable source links and retained decisions in pensions contributions / arrears.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Require reason and expected revision; request does not write off a receivable or decide accounting treatment. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped contributions / arrears source references
   ↓
Qualify write off request in pensions contributions / arrears
   ↓
Authorized pensions contributions / arrears reviewer
~~~

# Scalability

Page by the stable write off request identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior write off request readback state unchanged. Never infer a pass.

# Serialization

For persisted or transmitted evidence, bind record kind and format version, tenant and Book, immutable operation ID, applicable policy or pension scheme revision, and owner evidence reference. Store secrets by protected reference only. For transient state, use no separate wire or storage format.

# Testing

**Proposed; NotRun.** Original per-file IPX10: Payroll correction revises old period contribution from USD100 to USD110 after allocation. Expected: Preserve original receipt and amounts, append USD10 assessment correction; do not infer additional cash or rewrite a closed period. At Rev176 P02, verify the exact write off request evidence and independent status. USD100 deducted and USD80 confirmed by fund leaves USD20 outstanding; apply USD80 once to the right member and leave any unallocated money visible.
