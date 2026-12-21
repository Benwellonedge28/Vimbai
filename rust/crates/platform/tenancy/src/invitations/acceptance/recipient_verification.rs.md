# Ownership

This file owns recipient verification for Tenancy.

Exact owning design pin: [rust/crates/platform/tenancy/TENANCY-DESIGN.md:665](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/tenancy/TENANCY-DESIGN.md#L665).

# Does not own

This file does not own authentication, role definition, Book classification, encryption or financial posting.

# Invariants

Revision 75 source evidence: Planned module; absent at the pin. TENANCY-DESIGN.md line 665 specifies src/invitations/acceptance/recipient_verification.rs.

Required behavior: Compare the signed-in canonical intended principal and required current evidence. Never expose what another account was invited to.

Planned module; absent at the pin. TENANCY-DESIGN.md line 665 specifies src/invitations/acceptance/recipient_verification.rs.

Required behavior: Verify accepting principal matches qualified invite recipient and context; forwarded receipt is not authority.

**File-specific invariant:** Recipient verification binds the intended opaque recipient identity and current disposition, not opener or link holder. Generic refusal hides protected artifacts.

# Integration

```text
qualified identity or ownership relationship evidence
   ↓
recipient verification for Tenancy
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

IN75-08 (NotRun): User forwards an invitation or leaves it opened on a different signed-in account. Expected: Protected artifacts remain inaccessible. Only recipient-bound valid owner flow can accept; opening a link proves nothing.


---



### Revision 73: Recipient Verification For Tenancy

**Planned; NotRun.** `src/invitations/acceptance/recipient_verification.rs` is absent from `2187ba166dcc`; see [TENANCY-DESIGN.md](../../../TENANCY-DESIGN.md), pinned blob `80ecef0492b61ce14f3fa9668461d98a8460a7a3`, line 665.

Verify accepting principal matches qualified invite recipient and context; forwarded receipt is not authority.

Acceptance: BK73-02 (NotRun): Choose explicit Household, accept scoped invitation, reopen and restore. Expected: Household identity persists; nonmembers see no records and a restored archive does not regrant access.


### Revision 75: Recipient Verification For Tenancy

**Planned; NotRun.** `src/invitations/acceptance/recipient_verification.rs` is absent from `2187ba166dcc`; see [TENANCY-DESIGN.md](../../../TENANCY-DESIGN.md), pinned blob `80ecef0492b61ce14f3fa9668461d98a8460a7a3`, line 665.

Compare the signed-in canonical intended principal and required current evidence. Never expose what another account was invited to.

Acceptance: IN75-08 (NotRun): User forwards an invitation or leaves it opened on a different signed-in account. Expected: Protected artifacts remain inaccessible. Only recipient-bound valid owner flow can accept; opening a link proves nothing.

**File-specific proposed acceptance (NotRun):** An inert invitation names recipient A, opened by different synthetic account B. Report recipient mismatch/withheld status; no invitation details or membership effect.

Original acceptance trace: `BK73-02`. This is design qualification only; execution and owner acceptance remain NotRun.
