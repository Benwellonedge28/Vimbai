# Ownership

This file owns immediate component for purchases.

Exact planned placement: [pinned master](../../PURCHASES-DESIGN.md) at source line 759; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own supplier payment, Inventory mutation, statutory assessment or ledger posting.

# Invariants

Planned module, absent at the pin. PURCHASES-DESIGN.md line 759 specifies src/mixed_settlement/immediate_component.rs.

Required behavior: Use independently verified payment proof and exact eligible obligation, not cash expectation.

Reconciliation rule: A component descriptor retains supplied amount and currency as a recorded component of the original purchase revision separately from proof of actual payment.

# Integration

```text
authorized receipt, invoice or purchase evidence
   ↓
immediate component for purchases
   ↓
authorized purchase, Payables or Accounting consumer
```

# Scalability

No semantic limit is imposed on qualified records, native amounts or revisions. Use configurable budgets and stable cursors.

# Determinism

Freeze exact party, scope, source cut, currency and revisions. Equivalent replay cannot change monetary allocation.

# Resource safety

Use Safe Rust. Bound resource use, resume verified checkpoints and release transient state on cancellation.

# Errors

Distinguish invalid, unauthorized, partial, incomplete, conflicting and unknown outcomes. Never report unverified effects.

# Serialization

Use versioned exact native values and canonical scope, evidence and revision links. Minimize disclosed information.

# Testing

Historical case `PB85-15` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1876; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Toy stationery invoice indicates stated immediate component USD4 and no receipt; display USD4 as recorded amount and payment unknown.

PB85-15 (NotRun): Approved purchase with cash and noncash components, but one witness missing. Expected: Admit confirmed components independently; completion stays unknown with explicit gap.


---



### Revision 85: immediate component for purchases

**Planned; NotRun.** See [PURCHASES-DESIGN.md](../../PURCHASES-DESIGN.md), pinned blob `9245903a94f601e19ea06afa55f57912c470888b`, line 759.

Use independently verified payment proof and exact eligible obligation, not cash expectation.

Acceptance: PB85-15 (NotRun): Approved purchase with cash and noncash components, but one witness missing. Expected: Admit confirmed components independently; completion stays unknown with explicit gap.
