# Ownership

This file owns account status binding for Platform Identity.

Exact owning design pin: [rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md:969](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md#L969).

# Does not own

This file does not own economic subject relationships, tenant membership, security policy enforcement or Book access.

# Invariants

Planned module; absent at the pin. PLATFORM-IDENTITY-DESIGN.md line 969 specifies src/sessions/validation/account_status_binding.rs.

Required behavior: Recheck account active status; valid token lifetime doesn't cover suspension.

**File-specific invariant:** A session qualification report requires matching current owner account-status observation; a historical active result cannot qualify a request with current suspended/unknown account evidence.

# Integration

```text
qualified authentication or lifecycle evidence
   ↓
account status binding for Platform Identity
   ↓
authorised scope resolution and Security consumer
```

# Scalability

No semantic limit is imposed on qualified identities, grants, assertions or retained revisions. Page by stable scope and enforce explicit memory and work budgets.

# Determinism

Freeze scope, evidence cut, versions, owner evidence and stable ordering. Use exact amounts and versioned rounding or conversion policy.

# Resource safety

Safe Rust only. Use checked resources and bounded pages. Cancellation must preserve prior authoritative effects and their receipts.

# Errors

Distinguish validation, unauthorized scope, conflict, insufficient capacity, unsupported and unknown outcome. Do not expose protected details or infer success from missing evidence.

# Serialization

Version persisted or exchanged evidence. Bind scope, principal/subject identity, evidence type, revision and original operation reference. Do not serialize credentials; transient state has no independent wire format.

# Testing

IA74-02 (NotRun): An account is suspended while a legacy session is still within expiry. Expected: Qualified authorization rechecks current account/session evidence and blocks protected access; preserve legacy history.


---



### Revision 74: Account Status Binding For Platform Identity

**Planned; NotRun.** `src/sessions/validation/account_status_binding.rs` is absent from `2187ba166dcc`; see [PLATFORM-IDENTITY-DESIGN.md](../../../PLATFORM-IDENTITY-DESIGN.md), pinned blob `654aeb960978125dbedeb00ce7b143cac72e8053`, line 969.

Recheck account active status; valid token lifetime doesn't cover suspension.

Acceptance: IA74-02 (NotRun): An account is suspended while a legacy session is still within expiry. Expected: Qualified authorization rechecks current account/session evidence and blocks protected access; preserve legacy history.

**File-specific proposed acceptance (NotRun):** Mock account current owner status suspended while session record reports active historical observation. Protected handoff blocked, session history retained.

Original acceptance trace: `IA74-02`. This is design qualification only; execution and owner acceptance remain NotRun.
