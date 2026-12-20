<!-- Sales contract: reservation reference; planned design only, no implementation claimed. -->

# Ownership

This file owns Resolve Inventory reservation reference.

# Does not own

This file does not own Stock availability computation or reservation mutation.

# Invariants

Lost reply cannot justify submitting new operation

# Integration

~~~text
Inventory admission outcome
   ↓
Sales contract: reservation reference
   ↓
Order fulfilment projection
~~~

# Scalability

Lookup via original operation key

# Determinism

Commit status immutable at same cut

# Resource safety

Access rechecked before showing owner details

# Errors

Unknown distinct from no reservation

# Serialization

Scoped operation and owner outcome ref

# Testing

**Proposed; NotRun.** Two orders race and only original winner status recovered
