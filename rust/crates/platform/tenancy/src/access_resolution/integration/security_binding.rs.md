# Ownership

This file owns security binding for Tenancy.

Exact owning design pin: [rust/crates/platform/tenancy/TENANCY-DESIGN.md:909](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/tenancy/TENANCY-DESIGN.md#L909).

# Does not own

This file does not own authentication, role definition, Book classification, encryption or financial posting.

# Invariants

Planned module; absent at the pin. TENANCY-DESIGN.md line 909 specifies src/access_resolution/integration/security_binding.rs.

Required behavior: Keep membership eligibility separate from Security decision; denial cannot be bypassed by other profile or fallback.

**File-specific invariant:** Tenancy returns scoped membership evidence and route status; Security owns policy decision and no tenancy projection can mint a permit.

# Integration

```text
qualified identity or ownership relationship evidence
   ↓
security binding for Tenancy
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

BK73-12 (NotRun): Revoked organisation member retains a direct Book membership and tries protected and ordinary operations. Expected: Protected operations deny without current org membership; migration preserves legacy route compatibility only where safe and tracks retirement explicitly.


---



### Revision 73: Security Binding For Tenancy

**Planned; NotRun.** `src/access_resolution/integration/security_binding.rs` is absent from `2187ba166dcc`; see [TENANCY-DESIGN.md](../../../TENANCY-DESIGN.md), pinned blob `80ecef0492b61ce14f3fa9668461d98a8460a7a3`, line 909.

Keep membership eligibility separate from Security decision; denial cannot be bypassed by other profile or fallback.

Acceptance: BK73-12 (NotRun): Revoked organisation member retains a direct Book membership and tries protected and ordinary operations. Expected: Protected operations deny without current org membership; migration preserves legacy route compatibility only where safe and tracks retirement explicitly.

**File-specific proposed acceptance (NotRun):** An inert protected request has current-looking direct Book row but organization membership revoked and no Security decision. Route remains refused/Indeterminate; no access or state mutation.

Original acceptance trace: `BK73-12`. This is design qualification only; execution and owner acceptance remain NotRun.
