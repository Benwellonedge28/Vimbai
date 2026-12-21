<!-- Qualify reconciliation in pensions payroll integration; planned design only, no implementation claimed. -->

# Ownership

This file owns reconciliation administrative evidence status, stable source links and retained decisions in pensions payroll integration.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Produce independent totals for approved deductions, verified receipts and applied member allocations at same cut. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped payroll integration source references
   ↓
Qualify reconciliation in pensions payroll integration
   ↓
Authorized pensions payroll integration reviewer
~~~

# Scalability

Page by the stable reconciliation identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior reconciliation readback state unchanged. Never infer a pass.

# Serialization

For persisted or transmitted evidence, bind record kind and format version, tenant and Book, immutable operation ID, applicable policy or pension scheme revision, and owner evidence reference. Store secrets by protected reference only. For transient state, use no separate wire or storage format.

# Testing

**Proposed; NotRun.** Original per-file IPX09: Payroll deducts USD100; fund verifies only USD80 remitted. Expected: Preserve USD100 deducted, USD80 received, USD20 unmatched. Member allocation cannot total USD100 absent other verified funds. At Rev176 P08, verify the exact reconciliation evidence and independent status. Record counts agree but two members' balances were swapped; block cutover. A replay after losing a committed reply must return the original allocation without a second change.
