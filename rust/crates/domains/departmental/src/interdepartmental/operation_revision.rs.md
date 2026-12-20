<!-- Internal service revision proof; planned design only, no implementation claimed. -->

# Ownership

This file owns match received evidence to correct original request/publication.

# Does not own

This file does not own overwriting historic accepted details.

# Invariants

Q rev3 cannot accept Q rev2 evidence even with equal delivered/accepted quantities.

# Integration

~~~text
Current request and prior receipt references
   ↓
Internal service revision proof
   ↓
Admission compatibility
~~~

# Scalability

Check scoped receipt keys by immutable request edition.

# Determinism

Compare recipient, basis, revision and units.

# Resource safety

Preserve prior result on changed/duplicate inputs.

# Errors

OperationRevisionMismatch.

# Serialization

Store evidence relationship and typed failure.

# Testing

**Proposed; NotRun.** Swap original revision but keep amounts; reject.
