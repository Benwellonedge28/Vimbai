# Ownership

This file owns disputed amount for receivables.

Exact planned placement: [pinned master](../../RECEIVABLES-DESIGN.md) at source line 793; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own external settlement, invoice issuance, payment execution or ledger posting.

# Invariants

Planned module, absent at the pin. RECEIVABLES-DESIGN.md line 793 specifies src/open_items/disputed_amount.rs.

Required behavior: Keep disputed amount separate from cleared balance, preserve claim without treating it as a write-off.

Reconciliation rule: A supplied disputed-amount observation remains separate from original receivable amount and any approved resolution or allocation.

# Integration

```text
authorized debtor, invoice, or confirmed receipt evidence
   ↓
disputed amount for receivables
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

Historical case `SP81-06` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1779; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Toy item I1 has original recorded USD10 and disputed observation USD3, no resolution; read USD10 and USD3 unchanged with resolution absent.

SP81-06 (NotRun): Attempt supplier settlement with a live dispute hold and later authorize release for only half. Expected: No settlement on held portion; preserve hold history and exact remainder.


---



### Revision 81: disputed amount for receivables

**Planned; NotRun.** See [RECEIVABLES-DESIGN.md](../../RECEIVABLES-DESIGN.md), pinned blob `a366ea3ed98ee5e41ef849318b86a381d814cad6`, line 793.

Keep disputed amount separate from cleared balance, preserve claim without treating it as a write-off.

Acceptance: SP81-06 (NotRun): Attempt supplier settlement with a live dispute hold and later authorize release for only half. Expected: No settlement on held portion; preserve hold history and exact remainder.
