# Ownership

This file owns cross currency allocation for receivables.

Exact planned placement: [pinned master](../../../RECEIVABLES-DESIGN.md) at source line 1004; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own external settlement, invoice issuance, payment execution or ledger posting.

# Invariants

Planned module, absent at the pin. RECEIVABLES-DESIGN.md line 1004 specifies src/allocation/processing/cross_currency_allocation.rs.

Required behavior: Require qualified linked rate, amounts, accounting treatment and rounding policy, otherwise reject.

Reconciliation rule: A supplied cross-currency allocation proposal retains each original amount and currency plus source record reference separately, without conversion or applying money.

# Integration

```text
authorized debtor, invoice, or confirmed receipt evidence
   ↓
cross currency allocation for receivables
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

Historical case `SP81-04` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1777; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Toy proposal A1 references invoice USD5 and receipt EUR3; display both original typed amounts and allocation result missing, no substitute rate.

SP81-04 (NotRun): Attempt to allocate USD 30 evidence to EUR 30 payable without conversion proof. Expected: Reject mismatch; retain both native positions unchanged.


---



### Revision 81: cross currency allocation for receivables

**Planned; NotRun.** See [RECEIVABLES-DESIGN.md](../../../RECEIVABLES-DESIGN.md), pinned blob `a366ea3ed98ee5e41ef849318b86a381d814cad6`, line 1004.

Require qualified linked rate, amounts, accounting treatment and rounding policy, otherwise reject.

Acceptance: SP81-04 (NotRun): Attempt to allocate USD 30 evidence to EUR 30 payable without conversion proof. Expected: Reject mismatch; retain both native positions unchanged.
