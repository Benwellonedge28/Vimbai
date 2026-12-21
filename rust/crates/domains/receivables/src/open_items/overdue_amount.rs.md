# Ownership

This file owns overdue amount for receivables.

Exact planned placement: [pinned master](../../RECEIVABLES-DESIGN.md) at source line 792; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own external settlement, invoice issuance, payment execution or ledger posting.

# Invariants

Planned module, absent at the pin. RECEIVABLES-DESIGN.md line 792 specifies src/open_items/overdue_amount.rs.

Required behavior: Apply ageing convention to due unresolved items, excluding known future and separately reporting undated.

Reconciliation rule: Preserve externally supplied overdue amount and source cut independently from due amount and observed payment; do not calculate overdue status.

# Integration

```text
authorized debtor, invoice, or confirmed receipt evidence
   ↓
overdue amount for receivables
   ↓
authorized receivable and Accounting consumer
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

Historical case `SP81-11` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1784; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Toy report references overdue observation USD3 from cut C2, due amount USD5 and no payment evidence; read both separate values and missing payment.

SP81-11 (NotRun): Run ageing with two equally due items, a missing due date and one future installment. Expected: Tie ordering stable; missing is undated and future installment is not overdue.


---



### Revision 81: overdue amount for receivables

**Planned; NotRun.** See [RECEIVABLES-DESIGN.md](../../RECEIVABLES-DESIGN.md), pinned blob `a366ea3ed98ee5e41ef849318b86a381d814cad6`, line 792.

Apply ageing convention to due unresolved items, excluding known future and separately reporting undated.

Acceptance: SP81-11 (NotRun): Run ageing with two equally due items, a missing due date and one future installment. Expected: Tie ordering stable; missing is undated and future installment is not overdue.
