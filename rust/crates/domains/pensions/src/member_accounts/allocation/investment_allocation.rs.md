<!-- Qualify investment allocation in pensions member accounts / allocation; planned design only, no implementation claimed. -->

# Ownership

This file owns investment allocation administrative evidence status, stable source links and retained decisions in pensions member accounts / allocation.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Withholding, fund receipt and member allocation are independent. Partial receipts leave explicit unapplied or outstanding amounts. For investment allocation, match original operation, counterparty scope, exact amount/currency and event edition to independent evidence; preserve residuals and apply a matched fact once. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped member accounts / allocation source references
   ↓
Qualify investment allocation in pensions member accounts / allocation
   ↓
Authorized pensions member accounts / allocation reviewer
~~~

# Scalability

Page by the stable investment allocation identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior investment allocation readback state unchanged. Never infer a pass.

# Serialization

Version `deduction_ref`, `fund_receipt_ref`, `contribution_period`, `allocation_revision`, `exact_money`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At Rev176 P02, verify the exact investment allocation evidence and independent status. USD100 deducted and USD80 confirmed by fund leaves USD20 outstanding; apply USD80 once to the right member and leave any unallocated money visible.
