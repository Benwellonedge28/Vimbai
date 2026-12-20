<!-- Classify exactly one covered bucket; planned design only, no implementation claimed. -->

# Ownership

This file owns One bucket or undated.

# Does not own

This file does not own External action execution, credential handling or implicit journal effects.

# Invariants

Missing date never age zero.

# Integration

~~~text
Pinned non-overlapping boundary policy and effective day
   ↓
Classify exactly one covered bucket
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

**Proposed; NotRun.** Read 501 eligible items over scoped pages. A partial response cannot claim completeness or show zero outstanding; late movements enter a new snapshot.
