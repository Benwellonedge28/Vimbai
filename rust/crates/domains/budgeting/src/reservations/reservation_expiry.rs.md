# Ownership

This file owns reservation expiry for Budgeting.

Exact planned placement: [pinned master](../../BUDGETING-DESIGN.md) at source line 1374; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own statutory authority, security permission, cash, accounting recognition or ledger posting.

# Invariants

Planned module; absent at the pin. BUDGETING-DESIGN.md line 1374 specifies src/reservations/reservation_expiry.rs.

Required behavior: Use deterministic expiry cut; expiry cannot erase already converted portion or paid expense.

Reconciliation rule: The history descriptor retains supplied expiry date and original reservation revision separately from later observed release evidence.

# Integration

```text
authorised budget requester and externally qualified owner evidence
   ↓
reservation expiry for Budgeting
   ↓
authorised budget-control or reporting consumer
```

# Scalability

No semantic limit is imposed on qualified fiscal periods, budget lines or commitments. Page by stable scope and enforce explicit memory and work budgets.

# Determinism

Freeze scope, fiscal cut, versions, owner evidence and stable ordering. Use exact amounts and versioned rounding or conversion policy.

# Resource safety

Safe Rust only. Use checked resources and bounded pages. Cancellation must preserve prior authoritative effects and their receipts.

# Errors

Distinguish validation, unauthorized scope, conflict, insufficient capacity, unsupported and unknown outcome. Do not expose protected details or infer success from missing evidence.

# Serialization

Version persisted or exchanged evidence. Bind scope, currency, fiscal period, revision and original operation reference. Do not serialize credentials; transient state has no independent wire format.

# Testing

Historical case `PF70-07` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1538; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Mock reservation R1 edition 1 has supplied expiry date D1, no release observation; read D1 and release unknown.

PF70-07 (NotRun): End-of-year balances show unused authority without signed carry-forward. Expected: Close against historic period; no automatic next-year allowance. Approved carry-forward links two years without rewriting either.


---



### Revision 70: Reservation Expiry For Budgeting

**Planned; NotRun.** `src/reservations/reservation_expiry.rs` is absent from `2187ba166dcc`; see [BUDGETING-DESIGN.md](../../BUDGETING-DESIGN.md), pinned blob `22ee64f2ec6dda5d2d27c3ce2f20ac00dae50c5b`, line 1374.

Use deterministic expiry cut; expiry cannot erase already converted portion or paid expense.

Acceptance: PF70-07 (NotRun): End-of-year balances show unused authority without signed carry-forward. Expected: Close against historic period; no automatic next-year allowance. Approved carry-forward links two years without rewriting either.
