# Ownership

This file owns limit consistency for Risk.

Exact planned placement: [pinned master](../../RISK-DESIGN.md) at source line 1084; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own holdings custody, pure numerical methods, security authorization, independent audit or general-ledger posting.

# Invariants

Planned module; absent at the pin. RISK-DESIGN.md line 1084 specifies src/consistency/limit_consistency.rs.

Required behavior: Check current policy and position revision together at authoritative control; stale output is not permission.

Reconciliation rule: A supplied limit-reference descriptor stores recorded policy edition and source cut separately from reported review outcome, without calculating exposure limits.

# Integration

```text
qualified scope, exposure and model inputs
   ↓
limit consistency for Risk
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

Historical case `IR71-12` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1565; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Toy report references limit policy L1 edition 2 and review memorandum elsewhere referencing L1 edition 1; keep both editions, review for edition 2 unresolved.

IR71-12 (NotRun): Approved limit version changes and an older risk evaluation returns after a position revision changes. Expected: Reject old precondition for protected usage; record stale evaluation historically without treating it as current permission.


---



### Revision 71: Limit Consistency For Risk

**Planned; NotRun.** `src/consistency/limit_consistency.rs` is absent from `2187ba166dcc`; see [RISK-DESIGN.md](../../RISK-DESIGN.md), pinned blob `05c3cf5d3160e31f78660d9d6f374fd0dbe8f55d`, line 1084.

Check current policy and position revision together at authoritative control; stale output is not permission.

Acceptance: IR71-12 (NotRun): Approved limit version changes and an older risk evaluation returns after a position revision changes. Expected: Reject old precondition for protected usage; record stale evaluation historically without treating it as current permission.
