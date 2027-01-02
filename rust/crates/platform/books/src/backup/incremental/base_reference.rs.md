<!-- Backup / base reference; planned design only, no implementation claimed. -->

# Ownership

This file owns base reference for Books.

# Does not own

This file does not own institutional membership, legal ownership, commercial entitlements or financial effects. No protected effect is executed here.

# Invariants

Verify chain roots and cuts without recreating prior rights behind same Book ID. Only original scoped Book evidence qualifies history; it cannot enable sync, activate a writer, or change access.

# Integration

~~~text
qualified Book request or snapshot evidence
   ↓
Backup / base reference
   ↓
authorised Book, client or restore coordinator
~~~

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

**Proposed; NotRun.** At src/backup/incremental/base_reference.rs, use an isolated fixture for this contract: Verify chain roots and cuts without recreating prior rights behind same Book ID. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.

## As built, 2027-01-02

Built in `base_reference.rs`. Tested by `a_base_from_an_older_generation_does_not_qualify`.
