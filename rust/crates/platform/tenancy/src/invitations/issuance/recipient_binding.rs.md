# Ownership

This file owns recipient binding for Tenancy.

Exact owning design pin: [rust/crates/platform/tenancy/TENANCY-DESIGN.md:658](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/tenancy/TENANCY-DESIGN.md#L658).

# Does not own

This file does not own authentication, role definition, Book classification, encryption or financial posting.

# Invariants

Revision 75 source evidence: Planned module; absent at the pin. TENANCY-DESIGN.md line 658 specifies src/invitations/issuance/recipient_binding.rs.

Required behavior: Resolve existing account and key eligibility where required; unverified contact does not become a protected Invitee principal.

Planned module; absent at the pin. TENANCY-DESIGN.md line 658 specifies src/invitations/issuance/recipient_binding.rs.

Required behavior: Bind intended verified identity, not just name, and limit notification payload to permitted fields.

**File-specific invariant:** Recipient binding stores exact intended principal reference independent of delivery channel/display name; changing recipient requires a distinct qualified revision rather than retargeting existing invitation.

# Integration

```text
qualified identity or ownership relationship evidence
   ↓
recipient binding for Tenancy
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

BK73-02 (NotRun): Choose explicit Household, accept scoped invitation, reopen and restore. Expected: Household identity persists; nonmembers see no records and a restored archive does not regrant access.

IN75-02 (NotRun): A sender wants to invite someone not yet registered or not eligible for the current wrapped-key flow. Expected: Do not pretend legacy invite is created. New onboarding is explicit pending until recipient verification and qualified owner/key flow succeed.


---



### Revision 73: Recipient Binding For Tenancy

**Planned; NotRun.** `src/invitations/issuance/recipient_binding.rs` is absent from `2187ba166dcc`; see [TENANCY-DESIGN.md](../../../TENANCY-DESIGN.md), pinned blob `80ecef0492b61ce14f3fa9668461d98a8460a7a3`, line 658.

Bind intended verified identity, not just name, and limit notification payload to permitted fields.

Acceptance: BK73-02 (NotRun): Choose explicit Household, accept scoped invitation, reopen and restore. Expected: Household identity persists; nonmembers see no records and a restored archive does not regrant access.


### Revision 75: Recipient Binding For Tenancy

**Planned; NotRun.** `src/invitations/issuance/recipient_binding.rs` is absent from `2187ba166dcc`; see [TENANCY-DESIGN.md](../../../TENANCY-DESIGN.md), pinned blob `80ecef0492b61ce14f3fa9668461d98a8460a7a3`, line 658.

Resolve existing account and key eligibility where required; unverified contact does not become a protected Invitee principal.

Acceptance: IN75-02 (NotRun): A sender wants to invite someone not yet registered or not eligible for the current wrapped-key flow. Expected: Do not pretend legacy invite is created. New onboarding is explicit pending until recipient verification and qualified owner/key flow succeed.

**File-specific proposed acceptance (NotRun):** Two fictional principals share display name. Candidate issuance references A but recipient descriptor B is supplied. Refuse mismatch and do not reveal invitation content or change member set.

Original acceptance trace: `BK73-02`. This is design qualification only; execution and owner acceptance remain NotRun.
