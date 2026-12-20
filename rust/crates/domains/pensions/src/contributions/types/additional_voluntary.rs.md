<!-- Qualify additional voluntary in pensions contributions / types; planned design only, no implementation claimed. -->

# Ownership

This file owns additional voluntary administrative evidence status, stable source links and retained decisions in pensions contributions / types.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Withholding, fund receipt and member allocation are independent. Partial receipts leave explicit unapplied or outstanding amounts. For additional voluntary, pin the contributions / types record and its effective interval. Linked reference or upstream status does not advance a downstream state without its owner evidence. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped contributions / types source references
   ↓
Qualify additional voluntary in pensions contributions / types
   ↓
Authorized pensions contributions / types reviewer
~~~

# Scalability

Page by the stable additional voluntary identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior additional voluntary readback state unchanged. Never infer a pass.

# Serialization

Version `deduction_ref`, `fund_receipt_ref`, `contribution_period`, `allocation_revision`, `exact_money`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At Rev176 P02, verify the exact additional voluntary evidence and independent status. USD100 deducted and USD80 confirmed by fund leaves USD20 outstanding; apply USD80 once to the right member and leave any unallocated money visible.
