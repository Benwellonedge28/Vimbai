# Ownership

This file owns open item registry for receivables.

Exact planned placement: [pinned master](../../RECEIVABLES-DESIGN.md) at source line 787; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own external settlement, invoice issuance, payment execution or ledger posting.

# Invariants

Planned module, absent at the pin. RECEIVABLES-DESIGN.md line 787 specifies src/open_items/open_item_registry.rs.

Required behavior: Index stable debtor and source invoice identity by Book; cannot merge aliases by display name.

Reconciliation rule: The registry exposes distinct supplied item descriptors with origin identity and source edition; missing records are not fabricated.

# Integration

```text
authorized debtor, invoice, or confirmed receipt evidence
   ↓
open item registry for receivables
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

Historical case `SP81-12` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1785; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): A toy list expects invoice I1 and I2, but only I1 descriptor exists; show I1 present and I2 unresolved, not zero balance.

SP81-12 (NotRun): Restore identical totals but swap two debtor or creditor identifiers. Expected: Reject activation and report association mismatch; original history remains readable.


---



### Revision 81: open item registry for receivables

**Planned; NotRun.** See [RECEIVABLES-DESIGN.md](../../RECEIVABLES-DESIGN.md), pinned blob `a366ea3ed98ee5e41ef849318b86a381d814cad6`, line 787.

Index stable debtor and source invoice identity by Book; cannot merge aliases by display name.

Acceptance: SP81-12 (NotRun): Restore identical totals but swap two debtor or creditor identifiers. Expected: Reject activation and report association mismatch; original history remains readable.
