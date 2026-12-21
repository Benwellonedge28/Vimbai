<!-- Keep date error and zero days distinct; planned design only, no implementation claimed. -->

# Ownership

This file owns Non-overdue, overdue exact, or unknown.

# Does not own

This file does not own External action execution, credential handling or implicit journal effects.

# Invariants

A future or absent due date is not a negative ageing bucket.

# Integration

~~~text
Due date and Book-calendar cut
   ↓
Keep date error and zero days distinct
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
