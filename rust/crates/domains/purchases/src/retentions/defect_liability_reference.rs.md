# Ownership

This file owns defect liability reference for purchases.

Exact planned placement: [pinned master](../../PURCHASES-DESIGN.md) at source line 1505; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own supplier payment, Inventory mutation, statutory assessment or ledger posting.

# Invariants

Planned module, absent at the pin. PURCHASES-DESIGN.md line 1505 specifies src/retentions/defect_liability_reference.rs.

Required behavior: Keep defect/warranty condition and applicable time distinct from payment eligibility.

Reconciliation rule: An opaque supplied contractual document reference and date metadata remain separate from confirmed defects or any financial obligation.

# Integration

```text
authorized receipt, invoice or purchase evidence
   ↓
defect liability reference for purchases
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

Historical case `PB85-13` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1874; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): A mock stationery order PO1 references document D2 edition 3 but no observed defect or liability determination; read D2 and both outcomes missing.

PB85-13 (NotRun): Reach delivery milestone on order with retained sum but no release approval. Expected: Retention stays held; no payment or accounting receipt inferred.


---



### Revision 85: defect liability reference for purchases

**Planned; NotRun.** See [PURCHASES-DESIGN.md](../../PURCHASES-DESIGN.md), pinned blob `9245903a94f601e19ea06afa55f57912c470888b`, line 1505.

Keep defect/warranty condition and applicable time distinct from payment eligibility.

Acceptance: PB85-13 (NotRun): Reach delivery milestone on order with retained sum but no release approval. Expected: Retention stays held; no payment or accounting receipt inferred.
