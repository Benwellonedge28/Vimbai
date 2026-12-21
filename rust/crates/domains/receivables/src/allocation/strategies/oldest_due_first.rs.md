# Ownership

This file owns oldest due first for receivables.

Exact planned placement: [pinned master](../../../RECEIVABLES-DESIGN.md) at source line 993; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own external settlement, invoice issuance, payment execution or ledger posting.

# Invariants

Planned module, absent at the pin. RECEIVABLES-DESIGN.md line 993 specifies src/allocation/strategies/oldest_due_first.rs.

Required behavior: Sort by qualified due date then stable item ID; unresolved due date is separate policy outcome.

Reconciliation rule: A strategy-result metadata descriptor retains supplied ordering label, source cut and candidate result reference; no financial prioritization is recommended or executed.

# Integration

```text
authorized debtor, invoice, or confirmed receipt evidence
   ↓
oldest due first for receivables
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

File-specific proposed acceptance (NotRun): Toy archived proposal P1 carries strategy label DueOrder and candidate list IDs A/B; display both and actual allocation absent.

SP81-11 (NotRun): Run ageing with two equally due items, a missing due date and one future installment. Expected: Tie ordering stable; missing is undated and future installment is not overdue.


---



### Revision 81: oldest due first for receivables

**Planned; NotRun.** See [RECEIVABLES-DESIGN.md](../../../RECEIVABLES-DESIGN.md), pinned blob `a366ea3ed98ee5e41ef849318b86a381d814cad6`, line 993.

Sort by qualified due date then stable item ID; unresolved due date is separate policy outcome.

Acceptance: SP81-11 (NotRun): Run ageing with two equally due items, a missing due date and one future installment. Expected: Tie ordering stable; missing is undated and future installment is not overdue.
