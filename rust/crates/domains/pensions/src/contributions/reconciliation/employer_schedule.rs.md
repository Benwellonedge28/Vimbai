<!-- Qualify employer schedule in pensions contributions / reconciliation; planned design only, no implementation claimed. -->

# Ownership

This file owns employer schedule evidence, qualification and historical references in contributions / reconciliation.

# Does not own

This file does not own external determinations, mutation of source-owner records, cash movement, operational action, access granting or Ledger posting.

# Invariants

Administrative evidence only: compare observed records and prove their scope; do not execute the referenced workflow. The source companion specifies: Withholding, fund receipt and member allocation are independent. Partial receipts leave explicit unapplied or outstanding amounts. For employer schedule, preserve scoped stable IDs and effective relationship intervals; names and document presence cannot replace the applicable relationship evidence. Keep this contributions / reconciliation outcome distinct from downstream owner commitments.

# Integration

~~~text
Qualified contributions / reconciliation input for employer schedule
   ↓
Qualify employer schedule in pensions contributions / reconciliation
   ↓
Authorized pensions contributions / reconciliation reviewer
~~~

# Scalability

Page employer schedule by stable authorized scope and recorded revision; expose incomplete results without implied qualification.

# Determinism

Compare the exact employer schedule evidence edition and original source reference at the pinned scope; keep earlier cuts reproducible.

# Resource safety

Use safe Rust contracts and minimal scoped references; do not disclose protected source detail or proceed with unavailable authority.

# Errors

UnavailableEvidence or ScopeConflict leaves prior employer schedule unchanged; NotRun remains distinct from a qualified or observed outcome.

# Serialization

Version `deduction_ref`, `fund_receipt_ref`, `contribution_period`, `allocation_revision`, `exact_money`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise Rev176 P02 against the named employer schedule evidence kind: USD100 deducted and USD80 confirmed by fund leaves USD20 outstanding; apply USD80 once to the right member and leave any unallocated money visible.
