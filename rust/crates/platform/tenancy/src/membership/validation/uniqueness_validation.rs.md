# Ownership

This file owns uniqueness validation for Tenancy.

Exact owning design pin: [rust/crates/platform/tenancy/TENANCY-DESIGN.md:611](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/tenancy/TENANCY-DESIGN.md#L611).

# Does not own

This file does not own authentication, role definition, Book classification, encryption or financial posting.

# Invariants

Planned module; absent at the pin. TENANCY-DESIGN.md line 611 specifies src/membership/validation/uniqueness_validation.rs.

Required behavior: Validate active relation and owner constraints atomically; a detached count is insufficient.

**File-specific invariant:** Membership uniqueness is scoped by exact original principal/tenant/Book relationship and stable record identity; duplicate rows cannot count as two valid owners or memberships.

# Integration

```text
qualified identity or ownership relationship evidence
   ↓
uniqueness validation for Tenancy
   ↓
authorised Book service, Access Control or Security policy consumer
```

# Scalability

No semantic limit is imposed on qualified Books, memberships or retained history. Page by stable scope and enforce explicit memory and work budgets.

# Determinism

Freeze scope, generation cut, versions, owner evidence and stable ordering. Use exact amounts and versioned rounding or conversion policy.

# Resource safety

Safe Rust only. Use checked resources and bounded pages. Cancellation must preserve prior authoritative effects and their receipts.

# Errors

Distinguish validation, unauthorized scope, conflict, insufficient capacity, unsupported and unknown outcome. Do not expose protected details or infer success from missing evidence.

# Serialization

Version persisted or exchanged evidence. Bind scope, Book/organisation identity, evidence type, revision and original operation reference. Do not serialize credentials; transient state has no independent wire format.

# Testing

BK73-11 (NotRun): Two operators concurrently remove the last two valid institutional owners. Expected: At least one valid authorised owner remains; denied operation cannot undermine history or report success.


---



### Revision 73: Uniqueness Validation For Tenancy

**Planned; NotRun.** `src/membership/validation/uniqueness_validation.rs` is absent from `2187ba166dcc`; see [TENANCY-DESIGN.md](../../../TENANCY-DESIGN.md), pinned blob `80ecef0492b61ce14f3fa9668461d98a8460a7a3`, line 611.

Validate active relation and owner constraints atomically; a detached count is insufficient.

Acceptance: BK73-11 (NotRun): Two operators concurrently remove the last two valid institutional owners. Expected: At least one valid authorised owner remains; denied operation cannot undermine history or report success.

**File-specific proposed acceptance (NotRun):** Two toy records share one owner identity and one distinct owner exists; duplicate count cannot satisfy last-owner protection. Treat duplicate relationship unqualified and preserve set.

Original acceptance trace: `BK73-11`. This is design qualification only; execution and owner acceptance remain NotRun.
