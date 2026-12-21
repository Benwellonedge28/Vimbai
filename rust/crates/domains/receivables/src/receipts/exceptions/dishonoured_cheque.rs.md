# Ownership

This file owns dishonoured cheque for receivables.

Exact planned placement: [pinned master](../../../RECEIVABLES-DESIGN.md) at source line 969; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own external settlement, invoice issuance, payment execution or ledger posting.

# Invariants

Planned module, absent at the pin. RECEIVABLES-DESIGN.md line 969 specifies src/receipts/exceptions/dishonoured_cheque.rs.

Required behavior: Keep original observed instrument and independently qualified failure, never overwrite earlier valid facts.

Reconciliation rule: A supplied dishonour observation preserves original receipt reference, observed source document and edition separately from any reversal or balance effect.

# Integration

```text
authorized debtor, invoice, or confirmed receipt evidence
   ↓
dishonoured cheque for receivables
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

Historical case `SP81-10` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1783; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): A toy receipt R1 has dishonour memo D2 and no reversal receipt; display R1/D2, reversal unresolved.

SP81-10 (NotRun): Observe a broken settlement after prior payment application. Expected: Process linked verified reversal once, reopening exact applicable balance and preserving prior receipt.


---



### Revision 81: dishonoured cheque for receivables

**Planned; NotRun.** See [RECEIVABLES-DESIGN.md](../../../RECEIVABLES-DESIGN.md), pinned blob `a366ea3ed98ee5e41ef849318b86a381d814cad6`, line 969.

Keep original observed instrument and independently qualified failure, never overwrite earlier valid facts.

Acceptance: SP81-10 (NotRun): Observe a broken settlement after prior payment application. Expected: Process linked verified reversal once, reopening exact applicable balance and preserving prior receipt.
