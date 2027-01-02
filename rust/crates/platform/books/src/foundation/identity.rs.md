<!-- Foundation / identity; planned design only, no implementation claimed. -->

# Ownership

This file owns identity for Books.

# Does not own

This file does not own institutional membership, legal ownership, commercial entitlements or financial effects. No crypto implementation, protected execution or repository change.

# Invariants

Treat Book ID as stable through same-Book restore, rename and approved reclassification; independent copy receives explicit new identity. For shared profile rules test each selected descriptor: Personal, Household, Community, Hustle, Sole Trader and Company; unknown legacy descriptors remain unresolved.

# Integration

~~~text
qualified Book request or snapshot evidence
   ↓
Foundation / identity
   ↓
Authorized internal Book status or evidence consumer; source context: authorised Book, client or restore coordinator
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

**Proposed; NotRun.** On isolated Book fixtures verify treat Book ID as stable through same-Book restore, rename and approved reclassification; independent copy receives explicit new identity. A violating edition or mismatched scoped identity cannot change an existing authoritative owner record. For shared profile rules test each selected descriptor: Personal, Household, Community, Hustle, Sole Trader and Company; unknown legacy descriptors remain unresolved.

## As built, 2027-01-02

Built in `identity.rs`. Tested by `the_id_survives_restore_rename_and_reclassification_and_a_copy_gets_its_own`.
