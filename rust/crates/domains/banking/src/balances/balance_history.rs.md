<!-- Retain original account record versions; planned design only, no implementation claimed. -->

# Ownership

This file owns Immutable observation sequence.

# Does not own

This file does not own External action execution, credential handling or implicit journal effects.

# Invariants

Equal historical totals do not prove equal account mapping.

# Integration

~~~text
Stable account ID and fixed historical cut
   ↓
Retain original account record versions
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

**Proposed; NotRun.** Two historical feeds total the same amount but map to different accounts. Cutover blocks on original identity mismatch, while legacy reads stay unchanged.
