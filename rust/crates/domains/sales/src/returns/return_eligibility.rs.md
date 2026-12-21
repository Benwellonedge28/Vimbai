<!-- Guarded return eligibility headroom; planned design only, no implementation claimed. -->

# Ownership

This file owns return reservation against identified sale line.

# Does not own

This file does not own receipt, restock, credit issue or refund.

# Invariants

Pin original line, policy revision and qualified prior returns. Count a reserved unit only once as it advances to received, and reject competing reservations beyond exact headroom. Different intent under same operation is a conflict.

# Integration

~~~text
Sale line and qualified return evidence
   ↓
Guarded return eligibility headroom
   ↓
Return review and receiving handoff
~~~

# Scalability

Page receipt and reservation evidence at stable cut.

# Determinism

Use original ID and exact quantities.

# Resource safety

Unknown result retains reserved amount while outcome resolves.

# Errors

ReturnHeadroomExhausted, RevisionConflict, ChangedReplay.

# Serialization

Sale line, eligible/reserved/received units and owner receipt.

# Testing

**Proposed; NotRun.** Race two last-unit requests. Only one reserves, retry recovers that same result and neither has financial effect.
