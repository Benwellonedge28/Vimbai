# Ownership

This file owns selective claim projection for Domain Identity.

Exact owning design pin: [rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md:1212](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md#L1212).

# Does not own

This file does not own login authenticator, issuer secrets, tenancy membership or role grants.

# Invariants

Planned module; absent at the pin. DOMAINS-IDENTITY-DESIGN.md line 1212 specifies src/privacy/disclosure/selective_claim_projection.rs.

Required behavior: Keep claim provenance and correct minimal projection; no automatic wider disclosure on attached reference.

**File-specific invariant:** Only separately supplied permitted opaque claim-reference metadata is exposed, with independently reviewed provenance status and no personal attribute disclosure or credential verification.

# Integration

```text
qualified economic identity and provenance evidence
   ↓
selective claim projection for Domain Identity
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

IA74-13 (NotRun): Scoped disclosure includes exactly two permitted fields while confidential linked records exist. Expected: Authorized recipients get only permitted values; errors, explanations and exported metadata disclose no restricted fields.


---



### Revision 74: Selective Claim Projection For Domain Identity

**Planned; NotRun.** `src/privacy/disclosure/selective_claim_projection.rs` is absent from `2187ba166dcc`; see [DOMAINS-IDENTITY-DESIGN.md](../../../DOMAINS-IDENTITY-DESIGN.md), pinned blob `65277af63795d4bf3522d862d441107ce135915d`, line 1212.

Keep claim provenance and correct minimal projection; no automatic wider disclosure on attached reference.

Acceptance: IA74-13 (NotRun): Scoped disclosure includes exactly two permitted fields while confidential linked records exist. Expected: Authorized recipients get only permitted values; errors, explanations and exported metadata disclose no restricted fields.

**File-specific proposed acceptance (NotRun):** Two permitted synthetic claim-document labels and a withheld claim identifier exist. Reader returns allowed metadata only, no hidden identifier or material and no verification action.

Original acceptance trace: `IA74-13`. This is design qualification only; execution and owner acceptance remain NotRun.
