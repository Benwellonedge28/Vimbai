<!-- Qualify service definition revision; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve exact service identity and unit for requests and receipts.

# Does not own

This file does not own executing service action.

# Invariants

Evidence of seven delivered under old service edition cannot qualify Q rev3 automatically.

# Integration

~~~text
Approved service catalogue and scoped versioned request
   ↓
Qualify service definition revision
   ↓
Service evidence validator
~~~

# Scalability

Index by stable service and edition.

# Determinism

Match exact producer/basis/unit.

# Resource safety

Never substitute by service name.

# Errors

ServiceRevisionMismatch.

# Serialization

Store original service and approved request refs.

# Testing

**Proposed; NotRun.** Old-edition receipt leaves new totals unchanged.
