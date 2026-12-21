# Ownership

This file owns item reopening for receivables.

Exact planned placement: [pinned master](../../../RECEIVABLES-DESIGN.md) at source line 803; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own external settlement, invoice issuance, payment execution or ledger posting.

# Invariants

Planned module, absent at the pin. RECEIVABLES-DESIGN.md line 803 specifies src/open_items/lifecycle/item_reopening.rs.

Required behavior: Use linked owner reversal and original application identity, restoring only applicable amount once.

Reconciliation rule: A reopening observation preserves original earlier item history, source reference and later reported revision independently from any new receivable.

# Integration

```text
authorized debtor, invoice, or confirmed receipt evidence
   ↓
item reopening for receivables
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

File-specific proposed acceptance (NotRun): Toy item I1 has archived status observation H1 and reopening observation R2; read H1 and R2 linked to I1 with no new item created.

SP81-10 (NotRun): Observe a broken settlement after prior payment application. Expected: Process linked verified reversal once, reopening exact applicable balance and preserving prior receipt.


---



### Revision 81: item reopening for receivables

**Planned; NotRun.** See [RECEIVABLES-DESIGN.md](../../../RECEIVABLES-DESIGN.md), pinned blob `a366ea3ed98ee5e41ef849318b86a381d814cad6`, line 803.

Use linked owner reversal and original application identity, restoring only applicable amount once.

Acceptance: SP81-10 (NotRun): Observe a broken settlement after prior payment application. Expected: Process linked verified reversal once, reopening exact applicable balance and preserving prior receipt.
