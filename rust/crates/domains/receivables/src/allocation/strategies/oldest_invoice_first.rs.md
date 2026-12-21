# Ownership

This file owns oldest invoice first for receivables.

Exact planned placement: [pinned master](../../../RECEIVABLES-DESIGN.md) at source line 994; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own external settlement, invoice issuance, payment execution or ledger posting.

# Invariants

Planned module, absent at the pin. RECEIVABLES-DESIGN.md line 994 specifies src/allocation/strategies/oldest_invoice_first.rs.

Required behavior: Sort by immutable issue cut, keeping supplied timestamp and approved basis explicit.

Reconciliation rule: A supplied strategy proposal identifies its original ordering label, invoice IDs and source edition separately from any observed allocation.

# Integration

```text
authorized debtor, invoice, or confirmed receipt evidence
   ↓
oldest invoice first for receivables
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

File-specific proposed acceptance (NotRun): Mock proposal P2 records InvoiceOrder and invoice refs I1/I2; read P2/I1/I2 and confirmed allocation absent.

SP81-11 (NotRun): Run ageing with two equally due items, a missing due date and one future installment. Expected: Tie ordering stable; missing is undated and future installment is not overdue.


---



### Revision 81: oldest invoice first for receivables

**Planned; NotRun.** See [RECEIVABLES-DESIGN.md](../../../RECEIVABLES-DESIGN.md), pinned blob `a366ea3ed98ee5e41ef849318b86a381d814cad6`, line 994.

Sort by immutable issue cut, keeping supplied timestamp and approved basis explicit.

Acceptance: SP81-11 (NotRun): Run ageing with two equally due items, a missing due date and one future installment. Expected: Tie ordering stable; missing is undated and future installment is not overdue.
