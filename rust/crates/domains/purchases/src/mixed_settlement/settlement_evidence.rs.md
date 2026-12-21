# Ownership

This file owns settlement evidence for purchases.

Exact planned placement: [pinned master](../../PURCHASES-DESIGN.md) at source line 763; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own supplier payment, Inventory mutation, statutory assessment or ledger posting.

# Invariants

Planned module, absent at the pin. PURCHASES-DESIGN.md line 763 specifies src/mixed_settlement/settlement_evidence.rs.

Required behavior: Require distinct owner receipts for named scopes and compatible currencies; not inferred from invoice.

Reconciliation rule: A settlement-evidence reference retains the supplied original purchase ID and exact source document edition independently from actual applied or recognized state.

# Integration

```text
authorized receipt, invoice or purchase evidence
   ↓
settlement evidence for purchases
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

File-specific proposed acceptance (NotRun): Mock purchase P1 references payment observation E1 without confirmed application; read P1/E1 and application unknown.

PB85-15 (NotRun): Approved purchase with cash and noncash components, but one witness missing. Expected: Admit confirmed components independently; completion stays unknown with explicit gap.


---



### Revision 85: settlement evidence for purchases

**Planned; NotRun.** See [PURCHASES-DESIGN.md](../../PURCHASES-DESIGN.md), pinned blob `9245903a94f601e19ea06afa55f57912c470888b`, line 763.

Require distinct owner receipts for named scopes and compatible currencies; not inferred from invoice.

Acceptance: PB85-15 (NotRun): Approved purchase with cash and noncash components, but one witness missing. Expected: Admit confirmed components independently; completion stays unknown with explicit gap.
