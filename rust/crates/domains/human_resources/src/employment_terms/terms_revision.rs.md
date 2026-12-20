<!-- Immutable predecessor terms; planned design only, no implementation claimed. -->

# Ownership

This file owns track accepted term editions vs proposed extensions.

# Does not own

This file does not own reflecting requested ends as operative.

# Invariants

Previous end stays active with unaccepted fixed-term offer.

# Integration

~~~text
Original operative terms and independent acceptance
   ↓
Immutable predecessor terms
   ↓
Terms history
~~~

# Scalability

Page by effective intervals and worker scope.

# Determinism

Pin exact proposal digest before qualifying extension.

# Resource safety

No replacement based on proposal dates alone.

# Errors

ExtensionPending.

# Serialization

Serialize linked edition and applicability role.

# Testing

**Proposed; NotRun.** Unaccepted successor does not change old end.
