# Ownership

This file owns name matching binding for Domain Identity.

Exact owning design pin: [rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md:966](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md#L966).

# Does not own

This file does not own login authenticator, issuer secrets, tenancy membership or role grants.

# Invariants

Planned module; absent at the pin. DOMAINS-IDENTITY-DESIGN.md line 966 specifies src/resolution/matching/name_matching_binding.rs.

Required behavior: Treat names as non-unique. Resolve collision through authorized evidence review.

**File-specific invariant:** A supplied name-similarity observation never proves identity or permission.

# Integration

```text
qualified economic identity and provenance evidence
   ↓
name matching binding for Domain Identity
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

IA74-03 (NotRun): Identity source presents two distinct issuer/subject pairs with matching display email. Expected: No automatic account linking. Only qualified scoped evidence can approve a link, and original subjects remain attributable.


---



### Revision 74: Name Matching Binding For Domain Identity

**Planned; NotRun.** `src/resolution/matching/name_matching_binding.rs` is absent from `2187ba166dcc`; see [DOMAINS-IDENTITY-DESIGN.md](../../../DOMAINS-IDENTITY-DESIGN.md), pinned blob `65277af63795d4bf3522d862d441107ce135915d`, line 966.

Treat names as non-unique. Resolve collision through authorized evidence review.

Acceptance: IA74-03 (NotRun): Identity source presents two distinct issuer/subject pairs with matching display email. Expected: No automatic account linking. Only qualified scoped evidence can approve a link, and original subjects remain attributable.

**File-specific proposed acceptance (NotRun):** Toy identical labels A and B without reviewed source references remain distinct.

Original acceptance trace: `IA74-03`. This is design qualification only; execution and owner acceptance remain NotRun.
