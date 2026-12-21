# Ownership

This file owns reservation release for Budgeting.

Exact planned placement: [pinned master](../../BUDGETING-DESIGN.md) at source line 1377; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own statutory authority, security permission, cash, accounting recognition or ledger posting.

# Invariants

Planned module; absent at the pin. BUDGETING-DESIGN.md line 1377 specifies src/reservations/reservation_release.rs.

Required behavior: Release exact outstanding amount with checked expected revision and stable receipt.

Reconciliation rule: A recorded release reference remains linked to exact original reservation identity and edition; draft release and observed receipt are distinct.

# Integration

```text
authorised budget requester and externally qualified owner evidence
   ↓
reservation release for Budgeting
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

Historical case `PF70-02` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1533; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Toy request RL1 references reservation R2 edition 3 without receipt; read RL1/R2 and release unconfirmed.

PF70-02 (NotRun): A USD100 authority gets two concurrent valid USD70 and USD50 reservations. Expected: No more than USD100 is reserved. After the first reservation is committed or released the same demand is counted once.


---



### Revision 70: Reservation Release For Budgeting

**Planned; NotRun.** `src/reservations/reservation_release.rs` is absent from `2187ba166dcc`; see [BUDGETING-DESIGN.md](../../BUDGETING-DESIGN.md), pinned blob `22ee64f2ec6dda5d2d27c3ce2f20ac00dae50c5b`, line 1377.

Release exact outstanding amount with checked expected revision and stable receipt.

Acceptance: PF70-02 (NotRun): A USD100 authority gets two concurrent valid USD70 and USD50 reservations. Expected: No more than USD100 is reserved. After the first reservation is committed or released the same demand is counted once.
