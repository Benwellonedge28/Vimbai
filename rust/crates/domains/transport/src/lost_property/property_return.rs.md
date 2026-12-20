<!-- Qualified property return record; planned design only, no implementation claimed. -->

# Ownership

This file owns record evidence-backed returned property fact.

# Does not own

This file does not own release property or expose restricted imagery.

# Invariants

Matching description and other-Book claimant do not qualify ownership; missing destination acceptance remains unresolved.

# Integration

~~~text
Qualified custody references and scoped ownership evidence
   ↓
Qualified property return record
   ↓
Private lost-property case
~~~

# Scalability

Page only authorized items.

# Determinism

Pin event and ownership decision revision.

# Resource safety

Never expose photos/description on denied access.

# Errors

OwnershipUnverified, ScopeMismatch.

# Serialization

Keep claimant proof ref and permitted state.

# Testing

**Proposed; NotRun.** Cross-Book lookalike does not disclose or qualify.
