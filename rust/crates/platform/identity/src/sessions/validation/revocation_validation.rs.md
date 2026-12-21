# Ownership

This file owns revocation validation for Platform Identity.

Exact owning design pin: [rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md:972](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md#L972).

# Does not own

This file does not own economic subject relationships, tenant membership, security policy enforcement or Book access.

# Invariants

Planned module; absent at the pin. PLATFORM-IDENTITY-DESIGN.md line 972 specifies src/sessions/validation/revocation_validation.rs.

Required behavior: Refresh required current revocation evidence and return indeterminate if unconfirmed.

**File-specific invariant:** Revocation validation consumes only independent owner current status for exact referenced session. Missing or stale result cannot satisfy protected handoff.

# Integration

```text
qualified authentication or lifecycle evidence
   ↓
revocation validation for Platform Identity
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



### Revision 74: Revocation Validation For Platform Identity

**Planned; NotRun.** `src/sessions/validation/revocation_validation.rs` is absent from `2187ba166dcc`; see [PLATFORM-IDENTITY-DESIGN.md](../../../PLATFORM-IDENTITY-DESIGN.md), pinned blob `654aeb960978125dbedeb00ce7b143cac72e8053`, line 972.

Refresh required current revocation evidence and return indeterminate if unconfirmed.

Acceptance: IA74-12 (NotRun): Policy or assignment changes after an effective permission projection was cached. Expected: Current protected request revalidates authoritative revisions and does not reuse old permit or assume no risk.

**File-specific proposed acceptance (NotRun):** Fixture current session S2 has revocation evidence for S1 only. S2 qualification unknown and protected operation blocked.

Original acceptance trace: `IA74-12`. This is design qualification only; execution and owner acceptance remain NotRun.
