# Ownership

This file owns expiry validation for Platform Identity.

Exact owning design pin: [rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md:971](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md#L971).

# Does not own

This file does not own economic subject relationships, tenant membership, security policy enforcement or Book access.

# Invariants

Planned module; absent at the pin. PLATFORM-IDENTITY-DESIGN.md line 971 specifies src/sessions/validation/expiry_validation.rs.

Required behavior: Check applicable absolute/idle policy with authoritative time and retain explicit expiry reason.

**File-specific invariant:** Session expiry evidence is an opaque independent owner policy result, not a device-clock or credential computation. Absent current qualification keeps dependent operation blocked.

# Integration

```text
qualified authentication or lifecycle evidence
   ↓
expiry validation for Platform Identity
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



### Revision 74: Expiry Validation For Platform Identity

**Planned; NotRun.** `src/sessions/validation/expiry_validation.rs` is absent from `2187ba166dcc`; see [PLATFORM-IDENTITY-DESIGN.md](../../../PLATFORM-IDENTITY-DESIGN.md), pinned blob `654aeb960978125dbedeb00ce7b143cac72e8053`, line 971.

Check applicable absolute/idle policy with authoritative time and retain explicit expiry reason.

Acceptance: IA74-02 (NotRun): An account is suspended while a legacy session is still within expiry. Expected: Qualified authorization rechecks current account/session evidence and blocks protected access; preserve legacy history.

**File-specific proposed acceptance (NotRun):** Fixture owner expiry result Unknown and historical active status; report unknown qualification and no protected operation.

Original acceptance trace: `IA74-02`. This is design qualification only; execution and owner acceptance remain NotRun.
