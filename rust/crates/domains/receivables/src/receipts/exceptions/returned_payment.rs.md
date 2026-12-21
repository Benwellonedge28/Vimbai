# Ownership

This file owns returned payment for receivables.

Exact planned placement: [pinned master](../../../RECEIVABLES-DESIGN.md) at source line 968; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own external settlement, invoice issuance, payment execution or ledger posting.

# Invariants

Planned module, absent at the pin. RECEIVABLES-DESIGN.md line 968 specifies src/receipts/exceptions/returned_payment.rs.

Required behavior: Require exact returned leg evidence and expose affected applications, not a speculative negative receipt.

Reconciliation rule: A return observation references exact original receipt and version independently from any allocation or recognized balance correction.

# Integration

```text
authorized debtor, invoice, or confirmed receipt evidence
   ↓
returned payment for receivables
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

File-specific proposed acceptance (NotRun): Mock receipt R1 edition 2 has return observation T1 but no allocation reversal record; read both and allocation effect unresolved.

SP81-10 (NotRun): Observe a broken settlement after prior payment application. Expected: Process linked verified reversal once, reopening exact applicable balance and preserving prior receipt.


---



### Revision 81: returned payment for receivables

**Planned; NotRun.** See [RECEIVABLES-DESIGN.md](../../../RECEIVABLES-DESIGN.md), pinned blob `a366ea3ed98ee5e41ef849318b86a381d814cad6`, line 968.

Require exact returned leg evidence and expose affected applications, not a speculative negative receipt.

Acceptance: SP81-10 (NotRun): Observe a broken settlement after prior payment application. Expected: Process linked verified reversal once, reopening exact applicable balance and preserving prior receipt.
