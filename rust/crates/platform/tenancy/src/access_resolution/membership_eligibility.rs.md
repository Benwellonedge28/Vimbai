# Ownership

This file owns membership eligibility for Tenancy.

Exact owning design pin: [rust/crates/platform/tenancy/TENANCY-DESIGN.md:890](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/tenancy/TENANCY-DESIGN.md#L890).

# Does not own

This file does not own authentication, role definition, Book classification, encryption or financial posting.

# Invariants

Planned module; absent at the pin. TENANCY-DESIGN.md line 890 specifies src/access_resolution/membership_eligibility.rs.

Required behavior: Select qualified org membership for associated Book and direct active membership only for qualified independent Book.

**File-specific invariant:** Membership eligibility preserves distinct pending, active, expired, suspended and revoked states; direct Book compatibility does not restore organizational authority.

# Integration

```text
qualified identity or ownership relationship evidence
   ↓
membership eligibility for Tenancy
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



### Revision 73: Membership Eligibility For Tenancy

**Planned; NotRun.** `src/access_resolution/membership_eligibility.rs` is absent from `2187ba166dcc`; see [TENANCY-DESIGN.md](../../TENANCY-DESIGN.md), pinned blob `80ecef0492b61ce14f3fa9668461d98a8460a7a3`, line 890.

Select qualified org membership for associated Book and direct active membership only for qualified independent Book.

Acceptance: BK73-12 (NotRun): Revoked organisation member retains a direct Book membership and tries protected and ordinary operations. Expected: Protected operations deny without current org membership; migration preserves legacy route compatibility only where safe and tracks retirement explicitly.

**File-specific proposed acceptance (NotRun):** Toy membership with revoked organization link and active legacy Book label is eligible only for separately supported legacy ordinary view, not protected access. Return refused for protected request.

Original acceptance trace: `BK73-12`. This is design qualification only; execution and owner acceptance remain NotRun.
