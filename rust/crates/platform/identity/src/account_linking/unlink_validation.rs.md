# Ownership

This file owns unlink validation for Platform Identity.

Exact owning design pin: [rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md:1518](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md#L1518).

# Does not own

This file does not own economic subject relationships, tenant membership, security policy enforcement or Book access.

# Invariants

Planned module; absent at the pin. PLATFORM-IDENTITY-DESIGN.md line 1518 specifies src/account_linking/unlink_validation.rs.

Required behavior: Require approved identity lineage and current authority, preserve earlier provenance and qualifying access records.

**File-specific invariant:** Unlink proposal retains original lineage and requires exact current independent owner result. Missing qualification leaves existing linkage history and current observation untouched.

# Integration

```text
qualified authentication or lifecycle evidence
   ↓
unlink validation for Platform Identity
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

IA74-03 (NotRun): Identity source presents two distinct issuer/subject pairs with matching display email. Expected: No automatic account linking. Only qualified scoped evidence can approve a link, and original subjects remain attributable.


---



### Revision 74: Unlink Validation For Platform Identity

**Planned; NotRun.** `src/account_linking/unlink_validation.rs` is absent from `2187ba166dcc`; see [PLATFORM-IDENTITY-DESIGN.md](../../PLATFORM-IDENTITY-DESIGN.md), pinned blob `654aeb960978125dbedeb00ce7b143cac72e8053`, line 1518.

Require approved identity lineage and current authority, preserve earlier provenance and qualifying access records.

Acceptance: IA74-03 (NotRun): Identity source presents two distinct issuer/subject pairs with matching display email. Expected: No automatic account linking. Only qualified scoped evidence can approve a link, and original subjects remain attributable.

**File-specific proposed acceptance (NotRun):** Fixture unlink references relationship R2 but supplied owner result R1. Report blocked/stale and no unlink effected.

Original acceptance trace: `IA74-03`. This is design qualification only; execution and owner acceptance remain NotRun.
