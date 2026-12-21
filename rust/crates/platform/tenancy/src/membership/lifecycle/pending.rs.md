# Ownership

This file owns pending for Tenancy.

Exact owning design pin: [rust/crates/platform/tenancy/TENANCY-DESIGN.md:583](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/tenancy/TENANCY-DESIGN.md#L583).

# Does not own

This file does not own authentication, role definition, Book classification, encryption or financial posting.

# Invariants

Revision 75 source evidence: Planned module; absent at the pin. TENANCY-DESIGN.md line 583 specifies src/membership/lifecycle/pending.rs.

Required behavior: Keep unknown new-user onboarding staging separate from actual pending legacy membership requiring wrapped key.

Planned module; absent at the pin. TENANCY-DESIGN.md line 583 specifies src/membership/lifecycle/pending.rs.

Required behavior: Persist invite/account link in pending state. Claiming the invitation is not active membership until owner confirms.

**File-specific invariant:** Pending member is not active even if invitation delivery or acceptance was recorded. Owner-recorded activation is separate.

# Integration

```text
qualified identity or ownership relationship evidence
   ↓
pending for Tenancy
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



### Revision 73: Pending For Tenancy

**Planned; NotRun.** `src/membership/lifecycle/pending.rs` is absent from `2187ba166dcc`; see [TENANCY-DESIGN.md](../../../TENANCY-DESIGN.md), pinned blob `80ecef0492b61ce14f3fa9668461d98a8460a7a3`, line 583.

Persist invite/account link in pending state. Claiming the invitation is not active membership until owner confirms.

Acceptance: BK73-02 (NotRun): Choose explicit Household, accept scoped invitation, reopen and restore. Expected: Household identity persists; nonmembers see no records and a restored archive does not regrant access.


### Revision 75: Pending For Tenancy

**Planned; NotRun.** `src/membership/lifecycle/pending.rs` is absent from `2187ba166dcc`; see [TENANCY-DESIGN.md](../../../TENANCY-DESIGN.md), pinned blob `80ecef0492b61ce14f3fa9668461d98a8460a7a3`, line 583.

Keep unknown new-user onboarding staging separate from actual pending legacy membership requiring wrapped key.

Acceptance: IN75-02 (NotRun): A sender wants to invite someone not yet registered or not eligible for the current wrapped-key flow. Expected: Do not pretend legacy invite is created. New onboarding is explicit pending until recipient verification and qualified owner/key flow succeed.

**File-specific proposed acceptance (NotRun):** An inert invitation says accepted and new member record pending; no active revision/receipt is present. Keep Pending, no active access.

Original acceptance trace: `BK73-02`. This is design qualification only; execution and owner acceptance remain NotRun.
