<!-- Treat overlapping coverage without dropping records; planned design only, no implementation claimed. -->

# Ownership

This file owns Distinct overlap evidence and authorized active selection.

# Does not own

This file does not own External action execution, credential handling or implicit journal effects.

# Invariants

Equal USD20 rows with different IDs remain distinct.

# Integration

~~~text
Two versions and provider row identities
   ↓
Treat overlapping coverage without dropping records
   ↓
Authorized administrative and owner evidence consumers
~~~

# Scalability

Page fixed authorized observations and independently verified owner receipts.

# Determinism

Pin original identity and native Money/date roles.

# Resource safety

Preserve historical evidence and withhold partial claims.

# Errors

ScopeDenied, EvidenceIncomplete, OutcomeUnknown.

# Serialization

Carry original scoped references and explicit proof class.

# Testing

**Proposed; NotRun.** Import two identical-looking USD 20 entries with different qualified provider IDs, then retry identical feed bytes. Keep both entries, never import either twice, and flag missing statement continuation.
