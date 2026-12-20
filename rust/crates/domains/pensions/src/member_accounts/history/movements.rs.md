<!-- Qualify movements in pensions member accounts / history; planned design only, no implementation claimed. -->

# Ownership

This file owns movements evidence, qualification and historical references in member accounts / history.

# Does not own

This file does not own external determinations, mutation of source-owner records, cash movement, operational action, access granting or Ledger posting.

# Invariants

Administrative evidence only: compare observed records and prove their scope; do not execute the referenced workflow. The source companion specifies: Withholding, fund receipt and member allocation are independent. Partial receipts leave explicit unapplied or outstanding amounts. For movements, pin the member accounts / history record and its effective interval. Linked reference or upstream status does not advance a downstream state without its owner evidence. Keep this member accounts / history outcome distinct from downstream owner commitments.

# Integration

~~~text
Qualified member accounts / history input for movements
   ↓
Qualify movements in pensions member accounts / history
   ↓
Authorized pensions member accounts / history reviewer
~~~

# Scalability

Page movements by stable authorized scope and recorded revision; expose incomplete results without implied qualification.

# Determinism

Compare the exact movements evidence edition and original source reference at the pinned scope; keep earlier cuts reproducible.

# Resource safety

Use safe Rust contracts and minimal scoped references; do not disclose protected source detail or proceed with unavailable authority.

# Errors

UnavailableEvidence or ScopeConflict leaves prior movements unchanged; NotRun remains distinct from a qualified or observed outcome.

# Serialization

Version `deduction_ref`, `fund_receipt_ref`, `contribution_period`, `allocation_revision`, `exact_money`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise Rev176 P02 against the named movements evidence kind: USD100 deducted and USD80 confirmed by fund leaves USD20 outstanding; apply USD80 once to the right member and leave any unallocated money visible.
