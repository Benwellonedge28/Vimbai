<!-- Retain old and new qualified statement versions; planned design only, no implementation claimed. -->

# Ownership

This file owns Linked active version or mismatch.

# Does not own

This file does not own External action execution, credential handling or implicit journal effects.

# Invariants

Do not overwrite original on equal amount or changed account.

# Integration

~~~text
Original accepted scope and approved successor
   ↓
Retain old and new qualified statement versions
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
