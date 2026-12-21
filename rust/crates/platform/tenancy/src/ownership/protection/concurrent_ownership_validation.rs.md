# Ownership

This file owns concurrent ownership validation for Tenancy.

Exact owning design pin: [rust/crates/platform/tenancy/TENANCY-DESIGN.md:712](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/tenancy/TENANCY-DESIGN.md#L712).

# Does not own

This file does not own authentication, role definition, Book classification, encryption or financial posting.

# Invariants

Planned module; absent at the pin. TENANCY-DESIGN.md line 712 specifies src/ownership/protection/concurrent_ownership_validation.rs.

Required behavior: Validate last-owner count against same scope/version used for mutation before commit.

**File-specific invariant:** Two competing ownership removals must not produce ownerless organization; evaluate candidate against independently recorded current revision.

# Integration

```text
qualified identity or ownership relationship evidence
   ↓
concurrent ownership validation for Tenancy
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



### Revision 73: Concurrent Ownership Validation For Tenancy

**Planned; NotRun.** `src/ownership/protection/concurrent_ownership_validation.rs` is absent from `2187ba166dcc`; see [TENANCY-DESIGN.md](../../../TENANCY-DESIGN.md), pinned blob `80ecef0492b61ce14f3fa9668461d98a8460a7a3`, line 712.

Validate last-owner count against same scope/version used for mutation before commit.

Acceptance: BK73-11 (NotRun): Two operators concurrently remove the last two valid institutional owners. Expected: At least one valid authorised owner remains; denied operation cannot undermine history or report success.

**File-specific proposed acceptance (NotRun):** Toy initial owners A/B with two proposed removals at same revision. After confirmed A removal, stale B removal cannot qualify because B sole owner. Preserve one valid owner.

Original acceptance trace: `BK73-11`. This is design qualification only; execution and owner acceptance remain NotRun.
