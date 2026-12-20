<!-- Qualify payroll reversal in pensions payroll integration; planned design only, no implementation claimed. -->

# Ownership

This file owns payroll reversal administrative evidence status, stable source links and retained decisions in pensions payroll integration.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Require revised authoritative reversal reference; preserve already received cash and request reconciliation as needed. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped payroll integration source references
   ↓
Qualify payroll reversal in pensions payroll integration
   ↓
Authorized pensions payroll integration reviewer
~~~

# Scalability

Page by the stable payroll reversal identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior payroll reversal readback state unchanged. Never infer a pass.

# Serialization

For persisted or transmitted evidence, bind record kind and format version, tenant and Book, immutable operation ID, applicable policy or pension scheme revision, and owner evidence reference. Store secrets by protected reference only. For transient state, use no separate wire or storage format.

# Testing

**Proposed; NotRun.** Original per-file IPX10: Payroll correction revises old period contribution from USD100 to USD110 after allocation. Expected: Preserve original receipt and amounts, append USD10 assessment correction; do not infer additional cash or rewrite a closed period. At Rev176 P02, verify the exact payroll reversal evidence and independent status. USD100 deducted and USD80 confirmed by fund leaves USD20 outstanding; apply USD80 once to the right member and leave any unallocated money visible.
