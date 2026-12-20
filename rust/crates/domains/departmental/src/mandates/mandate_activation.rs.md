<!-- Approved successor mandate activation; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify exact approved obligation/department routing.

# Does not own

This file does not own moving obligations by default.

# Invariants

Merger approval cannot activate changed proposal or move unresolved ownership without verified maps.

# Integration

~~~text
Exact restructure version and validated mandate mapping
   ↓
Approved successor mandate activation
   ↓
Department lifecycle
~~~

# Scalability

Compare scoped obligation sets in batches.

# Determinism

Verify expected proposal revision and original operation.

# Resource safety

No repeat activation after lost reply.

# Errors

MappingUnresolved, IntentConflict.

# Serialization

Persist predecessor/successor and owner receipt.

# Testing

**Proposed; NotRun.** Replay valid cutover once; unresolved responsibility unchanged.
