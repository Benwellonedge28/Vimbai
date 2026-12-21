# Ownership

This file owns retention release requirement for purchases.

Exact planned placement: [pinned master](../../PURCHASES-DESIGN.md) at source line 1503; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own supplier payment, Inventory mutation, statutory assessment or ledger posting.

# Invariants

Planned module, absent at the pin. PURCHASES-DESIGN.md line 1503 specifies src/retentions/retention_release_requirement.rs.

Required behavior: Require all relevant criteria and active authority; a schedule date does not release.

Reconciliation rule: The supplied retention release requirement document and its revision remain independent of a reviewed release or actual settlement receipt.

# Integration

```text
authorized receipt, invoice or purchase evidence
   ↓
retention release requirement for purchases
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

File-specific proposed acceptance (NotRun): A mock purchase descriptor R2 references requirement L1 without observed release decision; display L1 and release unresolved.

PB85-13 (NotRun): Reach delivery milestone on order with retained sum but no release approval. Expected: Retention stays held; no payment or accounting receipt inferred.


---



### Revision 85: retention release requirement for purchases

**Planned; NotRun.** See [PURCHASES-DESIGN.md](../../PURCHASES-DESIGN.md), pinned blob `9245903a94f601e19ea06afa55f57912c470888b`, line 1503.

Require all relevant criteria and active authority; a schedule date does not release.

Acceptance: PB85-13 (NotRun): Reach delivery milestone on order with retained sum but no release approval. Expected: Retention stays held; no payment or accounting receipt inferred.
