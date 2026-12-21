# Ownership

This file owns idempotency context for Risk.

Exact planned placement: [pinned master](../../RISK-DESIGN.md) at source line 1085; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own holdings custody, pure numerical methods, security authorization, independent audit or general-ledger posting.

# Invariants

Planned module; absent at the pin. RISK-DESIGN.md line 1085 specifies src/consistency/idempotency_context.rs.

Required behavior: Bind immutable request, risk operation, scoped target and original receipt under authoritative identity.

Reconciliation rule: An inert replay descriptor records original operation ID and source evidence revision, with repeated observations not treated as new business effects.

# Integration

```text
qualified scope, exposure and model inputs
   ↓
idempotency context for Risk
   ↓
authorised risk, governance or reporting consumer
```

# Scalability

No semantic limit is imposed on qualified positions, transactions, observations or retained assessments. Page by stable scope and enforce explicit memory and work budgets.

# Determinism

Freeze scope, valuation cut, versions, owner evidence and stable ordering. Use exact amounts and versioned rounding or conversion policy.

# Resource safety

Safe Rust only. Use checked resources and bounded pages. Cancellation must preserve prior authoritative effects and their receipts.

# Errors

Distinguish validation, unauthorized scope, conflict, insufficient capacity, unsupported and unknown outcome. Do not expose protected details or infer success from missing evidence.

# Serialization

Version persisted or exchanged evidence. Bind scope, currency, applicable horizon, revision and original operation reference. Do not serialize credentials; transient state has no independent wire format.

# Testing

Historical case `IR71-15` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1568; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Toy review-result record R1 operation O2 appears twice; context view has one original identity, one replay, no additional finding or transaction.

IR71-15 (NotRun): Client loses reply after an observed settlement or authorized position allocation is recorded. Expected: Recover original operation receipt and do not duplicate position, settlement or ledger effects.


---



### Revision 71: Idempotency Context For Risk

**Planned; NotRun.** `src/consistency/idempotency_context.rs` is absent from `2187ba166dcc`; see [RISK-DESIGN.md](../../RISK-DESIGN.md), pinned blob `05c3cf5d3160e31f78660d9d6f374fd0dbe8f55d`, line 1085.

Bind immutable request, risk operation, scoped target and original receipt under authoritative identity.

Acceptance: IR71-15 (NotRun): Client loses reply after an observed settlement or authorized position allocation is recorded. Expected: Recover original operation receipt and do not duplicate position, settlement or ledger effects.
