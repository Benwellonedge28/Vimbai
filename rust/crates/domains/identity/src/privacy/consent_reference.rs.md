# Ownership

This file owns consent reference for Domain Identity.

Exact owning design pin: [rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md:1203](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md#L1203).

# Does not own

This file does not own login authenticator, issuer secrets, tenancy membership or role grants.

# Invariants

Planned module; absent at the pin. DOMAINS-IDENTITY-DESIGN.md line 1203 specifies src/privacy/consent_reference.rs.

Required behavior: Keep scoped consent reference and its validity, without creating substitute permission for incompatible use.

**File-specific invariant:** Retain an opaque administrative consent-document reference and review status for the exact ordinary record purpose; metadata does not grant access, disclose content or create consent.

# Integration

```text
qualified economic identity and provenance evidence
   ↓
consent reference for Domain Identity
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



### Revision 74: Consent Reference For Domain Identity

**Planned; NotRun.** `src/privacy/consent_reference.rs` is absent from `2187ba166dcc`; see [DOMAINS-IDENTITY-DESIGN.md](../../DOMAINS-IDENTITY-DESIGN.md), pinned blob `65277af63795d4bf3522d862d441107ce135915d`, line 1203.

Keep scoped consent reference and its validity, without creating substitute permission for incompatible use.

Acceptance: IA74-13 (NotRun): Scoped disclosure includes exactly two permitted fields while confidential linked records exist. Expected: Authorized recipients get only permitted values; errors, explanations and exported metadata disclose no restricted fields.

**File-specific proposed acceptance (NotRun):** Fixture two independently permitted synthetic fields and a withheld third; existing consent-reference document applies to purpose P1 only. Reader retains status metadata, no withheld identifier or value.

Original acceptance trace: `IA74-13`. This is design qualification only; execution and owner acceptance remain NotRun.
