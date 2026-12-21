# Ownership

This file owns initial ownership for Tenancy.

Exact owning design pin: [rust/crates/platform/tenancy/TENANCY-DESIGN.md:422](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/tenancy/TENANCY-DESIGN.md#L422).

# Does not own

This file does not own authentication, role definition, Book classification, encryption or financial posting.

# Invariants

Planned module; absent at the pin. TENANCY-DESIGN.md line 422 specifies src/organisations/registration/initial_ownership.rs.

Required behavior: Use one authoritative transaction with new active org registration or remain explicitly staging.

**File-specific invariant:** Initial organization owner relationship must be recorded alongside stable organization identity before reporting active organization; draft registration is not ownership.

# Integration

```text
qualified identity or ownership relationship evidence
   ↓
initial ownership for Tenancy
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



### Revision 73: Initial Ownership For Tenancy

**Planned; NotRun.** `src/organisations/registration/initial_ownership.rs` is absent from `2187ba166dcc`; see [TENANCY-DESIGN.md](../../../TENANCY-DESIGN.md), pinned blob `80ecef0492b61ce14f3fa9668461d98a8460a7a3`, line 422.

Use one authoritative transaction with new active org registration or remain explicitly staging.

Acceptance: BK73-11 (NotRun): Two operators concurrently remove the last two valid institutional owners. Expected: At least one valid authorised owner remains; denied operation cannot undermine history or report success.

**File-specific proposed acceptance (NotRun):** Toy registration proposal names organization O1 and candidate owner A but no confirmed owner relation. Keep pending, no organization activated or ownerless active state.

Original acceptance trace: `BK73-11`. This is design qualification only; execution and owner acceptance remain NotRun.
