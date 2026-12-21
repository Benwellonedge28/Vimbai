# Ownership

This file owns result for ABAC.

Exact planned placement: [pinned master](../../../ACCESS-CONTROL-DESIGN.md) at source line 1006; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own authentication, tenancy membership, independent approval authority or final execution.

# Invariants

Planned module; absent at the pin. ACCESS-CONTROL-DESIGN.md line 1006 specifies src/evaluation/result.rs.

Required behavior: Contribute typed permission result with obligations, distinct from final Security policy and resource effect.

Reconciliation rule: Evaluation result metadata keeps recorded permit, denial, indeterminate or absent result as distinct owner observations scoped to an original request.

# Integration

```text
typed evidence and qualified request scope
   ↓
result for ABAC
   ↓
authorised Security rule consumer
```

# Scalability

No semantic limit is imposed on qualified identities, grants, assertions or retained revisions. Page by stable scope and enforce explicit memory and work budgets.

# Determinism

Freeze scope, evidence cut, versions, owner evidence and stable ordering. Use exact amounts and versioned rounding or conversion policy.

# Resource safety

Safe Rust only. Use checked resources and bounded pages. Cancellation must preserve prior authoritative effects and their receipts.

# Errors

Distinguish validation, unauthorized scope, conflict, insufficient capacity, unsupported and unknown outcome. Do not expose protected details or infer success from missing evidence.

# Serialization

Version persisted or exchanged evidence. Bind scope, principal/subject identity, evidence type, revision and original operation reference. Do not serialize credentials; transient state has no independent wire format.

# Testing

Historical case `IA74-10` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../books/PROFILE-ACCEPTANCE.md) line 1629; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Mock Q1 denied, Q2 indeterminate and Q3 no result. Report three explicit different dispositions with no protected records.

IA74-10 (NotRun): Conditional rule returns compatibility allowed and an unsatisfied approval obligation. Expected: Keep existing response shape; qualified dispatch stays pending until satisfied current obligation and final Security decision.


---



### Revision 74: Result For Abac

**Planned; NotRun.** `src/evaluation/result.rs` is absent from `2187ba166dcc`; see [ACCESS-CONTROL-DESIGN.md](../../../ACCESS-CONTROL-DESIGN.md), pinned blob `06f06ecde6dd5876c8ed156ad322125b439cf7aa`, line 1006.

Contribute typed permission result with obligations, distinct from final Security policy and resource effect.

Acceptance: IA74-10 (NotRun): Conditional rule returns compatibility allowed and an unsatisfied approval obligation. Expected: Keep existing response shape; qualified dispatch stays pending until satisfied current obligation and final Security decision.
