# Ownership

This file owns approval binding for Tenancy.

Exact owning design pin: [rust/crates/platform/tenancy/TENANCY-DESIGN.md:705](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/tenancy/TENANCY-DESIGN.md#L705).

# Does not own

This file does not own authentication, role definition, Book classification, encryption or financial posting.

# Invariants

Planned module; absent at the pin. TENANCY-DESIGN.md line 705 specifies src/ownership/transfer/approval_binding.rs.

Required behavior: Bind exact prior owner, proposed successor, organization and expected version to approved scope.

**File-specific invariant:** Transfer approval reference binds exact original ownership relation, source/destination identity and requested edition independently of transfer effect.

# Integration

```text
qualified identity or ownership relationship evidence
   ↓
approval binding for Tenancy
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

BK73-10 (NotRun): Two tenants race to attach the same previously independent Book to different organisations. Expected: One authorised association at most; losing request does not expose destination data or leave dual ownership.


---



### Revision 73: Approval Binding For Tenancy

**Planned; NotRun.** `src/ownership/transfer/approval_binding.rs` is absent from `2187ba166dcc`; see [TENANCY-DESIGN.md](../../../TENANCY-DESIGN.md), pinned blob `80ecef0492b61ce14f3fa9668461d98a8460a7a3`, line 705.

Bind exact prior owner, proposed successor, organization and expected version to approved scope.

Acceptance: BK73-10 (NotRun): Two tenants race to attach the same previously independent Book to different organisations. Expected: One authorised association at most; losing request does not expose destination data or leave dual ownership.

**File-specific proposed acceptance (NotRun):** Two fabricated transfer candidates share approval label but different destination IDs; supplied reference only refers to A. Candidate B unqualified, no transfer.

Original acceptance trace: `BK73-10`. This is design qualification only; execution and owner acceptance remain NotRun.
