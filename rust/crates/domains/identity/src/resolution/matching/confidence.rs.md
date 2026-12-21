# Ownership

This file owns confidence for Domain Identity.

Exact owning design pin: [rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md:969](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md#L969).

# Does not own

This file does not own login authenticator, issuer secrets, tenancy membership or role grants.

# Invariants

Planned module; absent at the pin. DOMAINS-IDENTITY-DESIGN.md line 969 specifies src/resolution/matching/confidence.rs.

Required behavior: Record support and limitations of evidence, not label probability as verified identity.

**File-specific invariant:** A supplied confidence descriptor is not identity proof or permission.

# Integration

```text
qualified economic identity and provenance evidence
   ↓
confidence for Domain Identity
   ↓
authorised identity relationship or disclosure consumer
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

IA74-05 (NotRun): A profile marked verified by legacy document threshold is migrated without primary verification evidence. Expected: Retain historical status and source but don't upgrade assurance. Missing evidence remains explicit.


---



### Revision 74: Confidence For Domain Identity

**Planned; NotRun.** `src/resolution/matching/confidence.rs` is absent from `2187ba166dcc`; see [DOMAINS-IDENTITY-DESIGN.md](../../../DOMAINS-IDENTITY-DESIGN.md), pinned blob `65277af63795d4bf3522d862d441107ce135915d`, line 969.

Record support and limitations of evidence, not label probability as verified identity.

Acceptance: IA74-05 (NotRun): A profile marked verified by legacy document threshold is migrated without primary verification evidence. Expected: Retain historical status and source but don't upgrade assurance. Missing evidence remains explicit.

**File-specific proposed acceptance (NotRun):** Toy confidence label High without independent verification remains unqualified.

Original acceptance trace: `IA74-05`. This is design qualification only; execution and owner acceptance remain NotRun.
