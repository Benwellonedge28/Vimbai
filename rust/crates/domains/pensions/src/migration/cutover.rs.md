<!-- Pension member identity cutover; planned design only, no implementation claimed. -->

# Ownership

This file owns verifying scoped member and balance links before migration activation.

# Does not own

This file does not own rewriting identities or replaying allocations.

# Invariants

Equal counts and totals do not prove each balance remains linked to the correct member.

# Integration

~~~text
Frozen datasets and migration crosswalk
   ↓
Pension member identity cutover
   ↓
Activation gate
~~~

# Scalability

Stream links and checkpoint by snapshot.

# Determinism

Pin mappings and original allocation IDs.

# Resource safety

Leave existing state authoritative on incomplete reconciliation.

# Errors

MissingMapping, WrongMember and ReceiptConflict differ.

# Serialization

Record mappings, snapshot and check outcome.

# Testing

**Proposed; NotRun.** Swap two member balances preserving totals; block cutover and resolve prior allocations by original receipt.
