# Ownership

This file owns subject link for Domain Identity.

Exact owning design pin: [rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md:980](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md#L980).

# Does not own

This file does not own login authenticator, issuer secrets, tenancy membership or role grants.

# Invariants

Planned module; absent at the pin. DOMAINS-IDENTITY-DESIGN.md line 980 specifies src/resolution/linking/subject_link.rs.

Required behavior: Bind canonical economic subject linkage without altering platform account authentication or Book grants.

**File-specific invariant:** Subject link is an economic relationship reference not operational authority.

# Integration

```text
qualified economic identity and provenance evidence
   ↓
subject link for Domain Identity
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

IA74-04 (NotRun): An economic representative is verified but has no Book permission. Expected: The relationship is recorded; protected operations still require current Tenancy, Access Control and Security evidence.


---



### Revision 74: Subject Link For Domain Identity

**Planned; NotRun.** `src/resolution/linking/subject_link.rs` is absent from `2187ba166dcc`; see [DOMAINS-IDENTITY-DESIGN.md](../../../DOMAINS-IDENTITY-DESIGN.md), pinned blob `65277af63795d4bf3522d862d441107ce135915d`, line 980.

Bind canonical economic subject linkage without altering platform account authentication or Book grants.

Acceptance: IA74-04 (NotRun): An economic representative is verified but has no Book permission. Expected: The relationship is recorded; protected operations still require current Tenancy, Access Control and Security evidence.

**File-specific proposed acceptance (NotRun):** Toy subject S1 linked to S2 without Book permission; no grant.

Original acceptance trace: `IA74-04`. This is design qualification only; execution and owner acceptance remain NotRun.
