# Ownership

This file owns borrowing utilisation reference for Public Finance.

Exact planned placement: [pinned master](../../PUBLIC-FINANCE-DESIGN.md) at source line 2191; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own general budget balance mutation, custody, statutory decision-making, financial recognition or ledger posting.

# Invariants

Planned module; absent at the pin. PUBLIC-FINANCE-DESIGN.md line 2191 specifies src/borrowing_authority/borrowing_utilisation_reference.rs.

Required behavior: Bind Treasury verified draw against governing authority, allowing original receipt lookup on lost response.

Reconciliation rule: The administrative register preserves externally supplied utilization document identity and revision, without calculating headroom or approving borrowing.

# Integration

```text
qualified fiscal authority or scoped fiscal evidence
   ↓
borrowing utilisation reference for Public Finance
   ↓
authorised budget, Treasury or fiscal reporting consumer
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

Historical case `PF70-11` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1542; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): A fictional municipal paperwork register references utilization memo U1 version 3 with no assessment or borrowing receipt; read U1 and outcomes missing.

PF70-11 (NotRun): A borrowing ceiling, signed facility, verified draw and guarantee call occur independently. Expected: Separate available legal authority, debt exposure, received cash and guarantee liability assessment. No automatic debt or posting from approval.


---



### Revision 70: Borrowing Utilisation Reference For Public Finance

**Planned; NotRun.** `src/borrowing_authority/borrowing_utilisation_reference.rs` is absent from `2187ba166dcc`; see [PUBLIC-FINANCE-DESIGN.md](../../PUBLIC-FINANCE-DESIGN.md), pinned blob `6eb73fd5ad2436aabd08a7981132303a6c29a08a`, line 2191.

Bind Treasury verified draw against governing authority, allowing original receipt lookup on lost response.

Acceptance: PF70-11 (NotRun): A borrowing ceiling, signed facility, verified draw and guarantee call occur independently. Expected: Separate available legal authority, debt exposure, received cash and guarantee liability assessment. No automatic debt or posting from approval.
