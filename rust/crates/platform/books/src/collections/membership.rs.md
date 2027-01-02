<!-- Collection membership inventory; planned design only, no implementation claimed. -->

# Ownership

This file owns collection membership inventory for a named administrative cut.

# Does not own

This file does not own provider execution, protected data exposure, activation authority or payment.

# Invariants

Historical members stay linked to original owner scope after migration.

# Integration

~~~text
Qualified books inventory or administrative evidence
   ↓
Collection membership inventory
   ↓
Scoped auditor, registry or read-model consumer
~~~

# Scalability

Read bounded pages of scoped membership records using stable IDs.

# Determinism

Pin original owner identity, approved edition and cut when repeating collection membership inventory.

# Resource safety

Keep unresolved evidence out of qualification without overwriting or leaking original records.

# Errors

IncompleteMembershipEvidence, ScopeMismatch.

# Serialization

Encode scope, version, typed status and cut independently from projected labels.

# Testing

**Proposed; NotRun.** Synthetic: Historical members stay linked to original owner scope after migration. No external or owner state changes.

## As built, 2027-01-02

Built in `membership.rs`. Tested by `past_members_keep_their_original_scope`.
