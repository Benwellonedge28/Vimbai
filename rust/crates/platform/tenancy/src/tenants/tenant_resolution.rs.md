# Ownership

This file owns tenant resolution for Tenancy.

Exact owning design pin: [rust/crates/platform/tenancy/TENANCY-DESIGN.md:368](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/tenancy/TENANCY-DESIGN.md#L368).

# Does not own

This file does not own authentication, role definition, Book classification, encryption or financial posting.

# Invariants

Planned module; absent at the pin. TENANCY-DESIGN.md line 368 specifies src/tenants/tenant_resolution.rs.

Required behavior: Resolve explicit organization-owned or independent scope, with no defaults on failure/ambiguity.

**File-specific invariant:** Tenant resolution preserves exact tenant identity and association scope independently of Book/display names; unresolved multiple candidates cannot be collapsed.

# Integration

```text
qualified identity or ownership relationship evidence
   ↓
tenant resolution for Tenancy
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



### Revision 73: Tenant Resolution For Tenancy

**Planned; NotRun.** `src/tenants/tenant_resolution.rs` is absent from `2187ba166dcc`; see [TENANCY-DESIGN.md](../../TENANCY-DESIGN.md), pinned blob `80ecef0492b61ce14f3fa9668461d98a8460a7a3`, line 368.

Resolve explicit organization-owned or independent scope, with no defaults on failure/ambiguity.

Acceptance: BK73-10 (NotRun): Two tenants race to attach the same previously independent Book to different organisations. Expected: One authorised association at most; losing request does not expose destination data or leave dual ownership.

**File-specific proposed acceptance (NotRun):** Two fictional tenants have same name and competing Book association proposals. Keep both as separate candidates and ambiguity/refusal, no cross-tenant metadata or attachment.

Original acceptance trace: `BK73-10`. This is design qualification only; execution and owner acceptance remain NotRun.
