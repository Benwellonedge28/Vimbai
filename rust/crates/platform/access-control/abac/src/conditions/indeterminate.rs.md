# Ownership

This file owns indeterminate for ABAC.

Exact planned placement: [pinned master](../../../ACCESS-CONTROL-DESIGN.md) at source line 927; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own authentication, tenancy membership, independent approval authority or final execution.

# Invariants

Planned module; absent at the pin. ACCESS-CONTROL-DESIGN.md line 927 specifies src/conditions/indeterminate.rs.

Required behavior: Retain unavailable reason and affected obligation, preventing fallback to allow after provider/budget failure.

Reconciliation rule: Indeterminate metadata records the exact unresolved evidence category separately from explicit denial and known affirmative conditions; it never upgrades a read to permitted.

# Integration

```text
typed evidence and qualified request scope
   ↓
indeterminate for ABAC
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

Historical case `IA74-16` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../books/PROFILE-ACCEPTANCE.md) line 1635; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Mock condition owner response unknown, another explicitly denied. Report distinct unknown and denied status with no protected record data.

IA74-16 (NotRun): An authorization evaluator loses a required provider or runs out of configured evaluation budget. Expected: Report typed unknown or blocked; authoritative final policy must not infer permit. Preserve diagnosable scoped reason.


---



### Revision 74: Indeterminate For Abac

**Planned; NotRun.** `src/conditions/indeterminate.rs` is absent from `2187ba166dcc`; see [ACCESS-CONTROL-DESIGN.md](../../../ACCESS-CONTROL-DESIGN.md), pinned blob `06f06ecde6dd5876c8ed156ad322125b439cf7aa`, line 927.

Retain unavailable reason and affected obligation, preventing fallback to allow after provider/budget failure.

Acceptance: IA74-16 (NotRun): An authorization evaluator loses a required provider or runs out of configured evaluation budget. Expected: Report typed unknown or blocked; authoritative final policy must not infer permit. Preserve diagnosable scoped reason.
