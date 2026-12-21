# Ownership

This file owns consolidation request for Domain Identity.

Exact owning design pin: [rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md:989](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md#L989).

# Does not own

This file does not own login authenticator, issuer secrets, tenancy membership or role grants.

# Invariants

Planned module; absent at the pin. DOMAINS-IDENTITY-DESIGN.md line 989 specifies src/resolution/consolidation/consolidation_request.rs.

Required behavior: Bind exact proposed subject pair, authorized purpose and stable operation key for qualified consolidation.

**File-specific invariant:** Request identity and confirmed consolidation outcome remain distinct.

# Integration

```text
qualified economic identity and provenance evidence
   ↓
consolidation request for Domain Identity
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

IA74-14 (NotRun): A role grant or external link request is replayed after durable write but the response was lost. Expected: Lookup original scoped operation and immutable digest, return prior result once, and reject materially different replay.


---



### Revision 74: Consolidation Request For Domain Identity

**Planned; NotRun.** `src/resolution/consolidation/consolidation_request.rs` is absent from `2187ba166dcc`; see [DOMAINS-IDENTITY-DESIGN.md](../../../DOMAINS-IDENTITY-DESIGN.md), pinned blob `65277af63795d4bf3522d862d441107ce135915d`, line 989.

Bind exact proposed subject pair, authorized purpose and stable operation key for qualified consolidation.

Acceptance: IA74-14 (NotRun): A role grant or external link request is replayed after durable write but the response was lost. Expected: Lookup original scoped operation and immutable digest, return prior result once, and reject materially different replay.

**File-specific proposed acceptance (NotRun):** Toy request C9 with no receipt preserves both existing record IDs.

Original acceptance trace: `IA74-14`. This is design qualification only; execution and owner acceptance remain NotRun.
