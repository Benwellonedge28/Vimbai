# Ownership

This file owns overdue instalment for receivables.

Exact planned placement: [pinned master](../../../RECEIVABLES-DESIGN.md) at source line 812; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own external settlement, invoice issuance, payment execution or ledger posting.

# Invariants

Planned module, absent at the pin. RECEIVABLES-DESIGN.md line 812 specifies src/open_items/schedules/overdue_instalment.rs.

Required behavior: Require outstanding balance and known overdue calendar cut rather than assuming when absent.

Reconciliation rule: A supplied installment-status record carries exact installment ID and source cut separately from any payment or legal finding.

# Integration

```text
authorized debtor, invoice, or confirmed receipt evidence
   ↓
overdue instalment for receivables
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

Historical case `SP81-11` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1784; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): A toy schedule contains installment I1 with recorded label Overdue from cut C3 and no receipt; read I1/C3 and receipt missing.

SP81-11 (NotRun): Run ageing with two equally due items, a missing due date and one future installment. Expected: Tie ordering stable; missing is undated and future installment is not overdue.


---



### Revision 81: overdue instalment for receivables

**Planned; NotRun.** See [RECEIVABLES-DESIGN.md](../../../RECEIVABLES-DESIGN.md), pinned blob `a366ea3ed98ee5e41ef849318b86a381d814cad6`, line 812.

Require outstanding balance and known overdue calendar cut rather than assuming when absent.

Acceptance: SP81-11 (NotRun): Run ageing with two equally due items, a missing due date and one future installment. Expected: Tie ordering stable; missing is undated and future installment is not overdue.
