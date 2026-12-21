# Ownership

This file owns open item identity for receivables.

Exact planned placement: [pinned master](../../RECEIVABLES-DESIGN.md) at source line 788; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own external settlement, invoice issuance, payment execution or ledger posting.

# Invariants

Planned module, absent at the pin. RECEIVABLES-DESIGN.md line 788 specifies src/open_items/open_item_identity.rs.

Required behavior: Bind original owner identity, obligation occurrence and currency facet; migration must verify the complete relation.

Reconciliation rule: An open-item descriptor preserves original scoped document ID and edition rather than using debtor display name or amount as identity.

# Integration

```text
authorized debtor, invoice, or confirmed receipt evidence
   ↓
open item identity for receivables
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

File-specific proposed acceptance (NotRun): Two fictional office invoice references share display name and amount but IDs I1 and I2; read both as distinct items and no new allocation.

SP81-12 (NotRun): Restore identical totals but swap two debtor or creditor identifiers. Expected: Reject activation and report association mismatch; original history remains readable.


---



### Revision 81: open item identity for receivables

**Planned; NotRun.** See [RECEIVABLES-DESIGN.md](../../RECEIVABLES-DESIGN.md), pinned blob `a366ea3ed98ee5e41ef849318b86a381d814cad6`, line 788.

Bind original owner identity, obligation occurrence and currency facet; migration must verify the complete relation.

Acceptance: SP81-12 (NotRun): Restore identical totals but swap two debtor or creditor identifiers. Expected: Reject activation and report association mismatch; original history remains readable.
