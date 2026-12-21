# Ownership

This file owns organisation lookup for Tenancy.

Exact planned location: [pinned master](../../../TENANCY-DESIGN.md) line 427; design only, not implementation or execution evidence.

# Does not own

This file does not own authentication, role definition, Book classification, encryption or financial posting.

# Invariants

Planned module; absent at the pin. TENANCY-DESIGN.md line 427 specifies src/organisations/queries/organisation_lookup.rs.

Required behavior: Check scope before querying, treating stale cache and storage outage as unconfirmed instead of empty proof.

Reconciliation rule: An opaque lookup observation binds requested organisation ID to returned descriptor revision and distinguishes absence from missing observation.

# Integration

```text
qualified identity or ownership relationship evidence
   ↓
organisation lookup for Tenancy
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

Historical named case `BK73-12` (NotRun), verified [catalogue](../../../../books/PROFILE-ACCEPTANCE.md) line 1609.

File-specific proposed acceptance (NotRun): Synthetic query Q1 has no returned observation, Q2 reports no match; distinguish unknown from observed no match without external operation.

BK73-12 (NotRun): Revoked organisation member retains a direct Book membership and tries protected and ordinary operations. Expected: Protected operations deny without current org membership; migration preserves legacy route compatibility only where safe and tracks retirement explicitly.


---



### Revision 73: Organisation Lookup For Tenancy

**Planned; NotRun.** `src/organisations/queries/organisation_lookup.rs` is absent from `2187ba166dcc`; see [TENANCY-DESIGN.md](../../../TENANCY-DESIGN.md), pinned blob `80ecef0492b61ce14f3fa9668461d98a8460a7a3`, line 427.

Check scope before querying, treating stale cache and storage outage as unconfirmed instead of empty proof.

Acceptance: BK73-12 (NotRun): Revoked organisation member retains a direct Book membership and tries protected and ordinary operations. Expected: Protected operations deny without current org membership; migration preserves legacy route compatibility only where safe and tracks retirement explicitly.
