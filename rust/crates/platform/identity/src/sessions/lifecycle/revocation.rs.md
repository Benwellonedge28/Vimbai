# Ownership

This file owns revocation for Platform Identity.

Exact owning design pin: [rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md:988](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md#L988).

# Does not own

This file does not own economic subject relationships, tenant membership, security policy enforcement or Book access.

# Invariants

Planned module; absent at the pin. PLATFORM-IDENTITY-DESIGN.md line 988 specifies src/sessions/lifecycle/revocation.rs.

Required behavior: Revoke qualified current session with authoritative cut and retain previous evidence for authorized review.

**File-specific invariant:** Session revocation observation is opaque owner-reported state for exact session revision; missing result cannot mark revocation applied or grant access.

# Integration

```text
qualified authentication or lifecycle evidence
   ↓
revocation for Platform Identity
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

IA74-12 (NotRun): Policy or assignment changes after an effective permission projection was cached. Expected: Current protected request revalidates authoritative revisions and does not reuse old permit or assume no risk.


---



### Revision 74: Revocation For Platform Identity

**Planned; NotRun.** `src/sessions/lifecycle/revocation.rs` is absent from `2187ba166dcc`; see [PLATFORM-IDENTITY-DESIGN.md](../../../PLATFORM-IDENTITY-DESIGN.md), pinned blob `654aeb960978125dbedeb00ce7b143cac72e8053`, line 988.

Revoke qualified current session with authoritative cut and retain previous evidence for authorized review.

Acceptance: IA74-12 (NotRun): Policy or assignment changes after an effective permission projection was cached. Expected: Current protected request revalidates authoritative revisions and does not reuse old permit or assume no risk.

**File-specific proposed acceptance (NotRun):** Toy revocation proposed for S2 with owner result for S1. S2 unchanged and revocation pending, no session operation.

Original acceptance trace: `IA74-12`. This is design qualification only; execution and owner acceptance remain NotRun.
