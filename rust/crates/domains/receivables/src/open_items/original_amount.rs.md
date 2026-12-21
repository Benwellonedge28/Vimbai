# Ownership

This file owns original amount for receivables.

Exact planned placement: [pinned master](../../RECEIVABLES-DESIGN.md) at source line 789; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own external settlement, invoice issuance, payment execution or ledger posting.

# Invariants

Planned module, absent at the pin. RECEIVABLES-DESIGN.md line 789 specifies src/open_items/original_amount.rs.

Required behavior: Keep original exact issued amount immutable; credit and correction attach separately.

Reconciliation rule: Preserve original supplied amount, exact currency and source edition without replacing historical values with current observed amounts.

# Integration

```text
authorized debtor, invoice, or confirmed receipt evidence
   ↓
original amount for receivables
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

Historical case `SP81-01` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1774; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): A fictional invoice descriptor I1 edition 1 records USD5 and later amendment has USD7; historical read returns USD5 and original currency.

SP81-01 (NotRun): Record a USD 100 invoice, then a verified but unapplied USD 30 receipt. Expected: Invoice remains due 100; unapplied capacity is 30; no posting inferred.


---



### Revision 81: original amount for receivables

**Planned; NotRun.** See [RECEIVABLES-DESIGN.md](../../RECEIVABLES-DESIGN.md), pinned blob `a366ea3ed98ee5e41ef849318b86a381d814cad6`, line 789.

Keep original exact issued amount immutable; credit and correction attach separately.

Acceptance: SP81-01 (NotRun): Record a USD 100 invoice, then a verified but unapplied USD 30 receipt. Expected: Invoice remains due 100; unapplied capacity is 30; no posting inferred.
