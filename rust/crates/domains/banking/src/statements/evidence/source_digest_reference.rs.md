<!-- Bind exact bytes identity to import; planned design only, no implementation claimed. -->

# Ownership

This file owns Recorded provenance or conflict.

# Does not own

This file does not own External action execution, credential handling or implicit journal effects.

# Invariants

Changed bytes cannot reuse same operation without conflict.

# Integration

~~~text
Scoped original operation and expected digest
   ↓
Bind exact bytes identity to import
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

**Proposed; NotRun.** Source import commits then reply is lost. Original request lookup returns one durable import and unchanged row count; a changed payload under the same ID conflicts.
