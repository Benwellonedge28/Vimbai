# Ownership

This file owns due amount for receivables.

Exact planned placement: [pinned master](../../RECEIVABLES-DESIGN.md) at source line 791; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own external settlement, invoice issuance, payment execution or ledger posting.

# Invariants

Planned module, absent at the pin. RECEIVABLES-DESIGN.md line 791 specifies src/open_items/due_amount.rs.

Required behavior: Include only outstanding installments due at declared calendar cut with verified terms.

Reconciliation rule: Keep supplied due amount and original amount in separate versioned source fields, with missing due value not substituted by total.

# Integration

```text
authorized debtor, invoice, or confirmed receipt evidence
   ↓
due amount for receivables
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

File-specific proposed acceptance (NotRun): Dummy invoice record originally USD12 with no supplied due field; read USD12 original and due unknown rather than USD12 or zero.

SP81-11 (NotRun): Run ageing with two equally due items, a missing due date and one future installment. Expected: Tie ordering stable; missing is undated and future installment is not overdue.


---



### Revision 81: due amount for receivables

**Planned; NotRun.** See [RECEIVABLES-DESIGN.md](../../RECEIVABLES-DESIGN.md), pinned blob `a366ea3ed98ee5e41ef849318b86a381d814cad6`, line 791.

Include only outstanding installments due at declared calendar cut with verified terms.

Acceptance: SP81-11 (NotRun): Run ageing with two equally due items, a missing due date and one future installment. Expected: Tie ordering stable; missing is undated and future installment is not overdue.
