# Ownership

This file owns link validation for Platform Identity.

Exact owning design pin: [rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md:1512](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md#L1512).

# Does not own

This file does not own economic subject relationships, tenant membership, security policy enforcement or Book access.

# Invariants

Planned module; absent at the pin. PLATFORM-IDENTITY-DESIGN.md line 1512 specifies src/account_linking/link_validation.rs.

Required behavior: Check issuer, proof, scope and current status independently, returning pending where evidence is incomplete.

**File-specific invariant:** Account-link proposal binds exact opaque issuer/subject reference pairs and current owner qualification, not display label equality. Missing or mismatched independent result blocks proposal; no actual links created.

# Integration

```text
qualified authentication or lifecycle evidence
   ↓
link validation for Platform Identity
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



### Revision 74: Link Validation For Platform Identity

**Planned; NotRun.** `src/account_linking/link_validation.rs` is absent from `2187ba166dcc`; see [PLATFORM-IDENTITY-DESIGN.md](../../PLATFORM-IDENTITY-DESIGN.md), pinned blob `654aeb960978125dbedeb00ce7b143cac72e8053`, line 1512.

Check issuer, proof, scope and current status independently, returning pending where evidence is incomplete.

Acceptance: IA74-03 (NotRun): Identity source presents two distinct issuer/subject pairs with matching display email. Expected: No automatic account linking. Only qualified scoped evidence can approve a link, and original subjects remain attributable.

**File-specific proposed acceptance (NotRun):** Toy pairs issuer I1/subject S and issuer I2/subject S share label. Linking proposal has independent qualification for I1 only. Return mismatch and both descriptors unchanged.

Original acceptance trace: `IA74-03`. This is design qualification only; execution and owner acceptance remain NotRun.
