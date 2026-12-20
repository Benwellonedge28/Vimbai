<!-- Aggregate complete approved cohort; planned design only, no implementation claimed. -->

# Ownership

This file owns Paged qualified totals or incomplete.

# Does not own

This file does not own External action execution, credential handling or implicit journal effects.

# Invariants

Absence of last item cannot imply no overdue balance.

# Integration

~~~text
Authorized debtor set and covered pages
   ↓
Aggregate complete approved cohort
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
