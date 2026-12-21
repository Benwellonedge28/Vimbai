# Ownership

This file owns organisation projection for Tenancy.

Exact planned location: [pinned master](../../../TENANCY-DESIGN.md) line 429; design only, not implementation or execution evidence.

# Does not own

This file does not own authentication, role definition, Book classification, encryption or financial posting.

# Invariants

Planned module; absent at the pin. TENANCY-DESIGN.md line 429 specifies src/organisations/queries/organisation_projection.rs.

Required behavior: Keep legacy identifiers and sanitized roles; no elevation from displayed organization name.

Reconciliation rule: Projection retains original profile version and explicitly marks unsupported representation rather than relabeling.

# Integration

```text
qualified identity or ownership relationship evidence
   ↓
organisation projection for Tenancy
   ↓
authorised Book service, Access Control or Security policy consumer
```

# Scalability

No semantic limit is imposed on qualified Books, memberships or retained history. Page by stable scope and enforce explicit memory and work budgets.

# Determinism

Freeze scope, generation cut, versions, owner evidence and stable ordering. Use exact amounts and versioned rounding or conversion policy.

# Resource safety

Safe Rust only. Use checked resources and bounded pages. Cancellation must preserve prior authoritative effects and their receipts.

# Errors

Distinguish validation, unauthorized scope, conflict, insufficient capacity, unsupported and unknown outcome. Do not expose protected details or infer success from missing evidence.

# Serialization

Version persisted or exchanged evidence. Bind scope, Book/organisation identity, evidence type, revision and original operation reference. Do not serialize credentials; transient state has no independent wire format.

# Testing

Historical named case `BK73-16` (NotRun), verified [catalogue](../../../../books/PROFILE-ACCEPTANCE.md) line 1613.

File-specific proposed acceptance (NotRun): A supplied descriptor uses schema V2 and display adapter recognises only V1; report unsupported projection while original V2 descriptor remains intact.

BK73-16 (NotRun): A rollout changes compatibility readers, and old builds cannot safely represent a new explicit profile. Expected: Keep a qualified legacy representation where supported; otherwise hide unavailable new creation behind negotiation, not lossy projection.


---



### Revision 73: Organisation Projection For Tenancy

**Planned; NotRun.** `src/organisations/queries/organisation_projection.rs` is absent from `2187ba166dcc`; see [TENANCY-DESIGN.md](../../../TENANCY-DESIGN.md), pinned blob `80ecef0492b61ce14f3fa9668461d98a8460a7a3`, line 429.

Keep legacy identifiers and sanitized roles; no elevation from displayed organization name.

Acceptance: BK73-16 (NotRun): A rollout changes compatibility readers, and old builds cannot safely represent a new explicit profile. Expected: Keep a qualified legacy representation where supported; otherwise hide unavailable new creation behind negotiation, not lossy projection.
