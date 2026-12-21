<!-- Purpose-bound territory scope; planned design only, no implementation claimed. -->

# Ownership

This file owns territory candidate sets for an explicit activity role.

# Does not own

This file does not own legal determination or residence verification.

# Invariants

Never collapse employment, residency and selling into one actor location

# Integration

~~~text
Scoped activity facts
   ↓
Purpose-bound territory scope
   ↓
Jurisdiction resolver
~~~

# Scalability

Page only requested role results

# Determinism

Freeze facts, role and edition

# Resource safety

Do not disclose data from other roles

# Errors

MissingRole differs from empty candidates

# Serialization

Named activity role and scoped territory refs

# Testing

**Proposed; NotRun.** Working in A, residing in B and selling in C produce separate results; missing role is rejected.
