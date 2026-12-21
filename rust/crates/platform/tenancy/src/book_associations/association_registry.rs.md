# Ownership

This file owns association registry for Tenancy.

Exact planned location: [pinned master](../../TENANCY-DESIGN.md) line 752; design only, not implementation or execution evidence.

# Does not own

This file does not own authentication, role definition, Book classification, encryption or financial posting.

# Invariants

Planned module; absent at the pin. TENANCY-DESIGN.md line 752 specifies src/book_associations/association_registry.rs.

Required behavior: Enforce uniqueness under same authoritative mutation, refusing a second concurrent destination.

Reconciliation rule: Registry views preserve the original association identity and separate pending proposals from observed committed association history.

# Integration

```text
qualified identity or ownership relationship evidence
   ↓
association registry for Tenancy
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

Historical named case `BK73-10` (NotRun), verified [catalogue](../../../books/PROFILE-ACCEPTANCE.md) line 1607.

File-specific proposed acceptance (NotRun): Two inert proposed association entries share one Book ID but distinct organisation IDs; no committed observation exists, so neither entry displays as the current committed association.

BK73-10 (NotRun): Two tenants race to attach the same previously independent Book to different organisations. Expected: One authorised association at most; losing request does not expose destination data or leave dual ownership.


---



### Revision 73: Association Registry For Tenancy

**Planned; NotRun.** `src/book_associations/association_registry.rs` is absent from `2187ba166dcc`; see [TENANCY-DESIGN.md](../../TENANCY-DESIGN.md), pinned blob `80ecef0492b61ce14f3fa9668461d98a8460a7a3`, line 752.

Enforce uniqueness under same authoritative mutation, refusing a second concurrent destination.

Acceptance: BK73-10 (NotRun): Two tenants race to attach the same previously independent Book to different organisations. Expected: One authorised association at most; losing request does not expose destination data or leave dual ownership.
