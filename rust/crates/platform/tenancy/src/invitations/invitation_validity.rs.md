# Ownership

This file owns invitation validity for Tenancy.

Exact owning design pin: [rust/crates/platform/tenancy/TENANCY-DESIGN.md:653](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/tenancy/TENANCY-DESIGN.md#L653).

# Does not own

This file does not own authentication, role definition, Book classification, encryption or financial posting.

# Invariants

Revision 75 source evidence: Planned module; absent at the pin. TENANCY-DESIGN.md line 653 specifies src/invitations/invitation_validity.rs.

Required behavior: Recheck original invite version, recipient binding and qualified expiry immediately before sending or accepting.

Planned module; absent at the pin. TENANCY-DESIGN.md line 653 specifies src/invitations/invitation_validity.rs.

Required behavior: Recheck expiry, invite revision, eligible issuer and current authority before accepting.

**File-specific invariant:** Invitation expiry and revoked states remain separate from delivered/accepted history; stale invitation cannot qualify new acceptance.

# Integration

```text
qualified identity or ownership relationship evidence
   ↓
invitation validity for Tenancy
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

IN75-07 (NotRun): An invite reaches expiry or is revoked between queue and eventual receipt. Expected: Recheck before send and acceptance; no grant after expiry/revocation. Preserve qualified notice history.


---



### Revision 73: Invitation Validity For Tenancy

**Planned; NotRun.** `src/invitations/invitation_validity.rs` is absent from `2187ba166dcc`; see [TENANCY-DESIGN.md](../../TENANCY-DESIGN.md), pinned blob `80ecef0492b61ce14f3fa9668461d98a8460a7a3`, line 653.

Recheck expiry, invite revision, eligible issuer and current authority before accepting.

Acceptance: BK73-12 (NotRun): Revoked organisation member retains a direct Book membership and tries protected and ordinary operations. Expected: Protected operations deny without current org membership; migration preserves legacy route compatibility only where safe and tracks retirement explicitly.


### Revision 75: Invitation Validity For Tenancy

**Planned; NotRun.** `src/invitations/invitation_validity.rs` is absent from `2187ba166dcc`; see [TENANCY-DESIGN.md](../../TENANCY-DESIGN.md), pinned blob `80ecef0492b61ce14f3fa9668461d98a8460a7a3`, line 653.

Recheck original invite version, recipient binding and qualified expiry immediately before sending or accepting.

Acceptance: IN75-07 (NotRun): An invite reaches expiry or is revoked between queue and eventual receipt. Expected: Recheck before send and acceptance; no grant after expiry/revocation. Preserve qualified notice history.

**File-specific proposed acceptance (NotRun):** A toy invitation marked delivered on earlier edition receives later expired marker. Preserve delivery history, current acceptance refused with no active membership.

Original acceptance trace: `BK73-12`. This is design qualification only; execution and owner acceptance remain NotRun.
