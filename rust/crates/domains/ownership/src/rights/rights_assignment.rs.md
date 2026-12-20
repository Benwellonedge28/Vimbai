<!-- Bind only qualified rights assignments; planned design only, no implementation claimed. -->

# Ownership

This file owns specific evidence-backed link of right, interest and cut.

# Does not own

This file does not own Book membership or issue effects.

# Invariants

Economic rights, ordinary vote and reserved consent remain independent assignments

# Integration

~~~text
Qualified terms and record-date authority
   ↓
Bind only qualified rights assignments
   ↓
Authorized rights view
~~~

# Scalability

Index rights by interest and scope

# Determinism

Replay exact source and rule version

# Resource safety

Revoked role does not erase historic evidence but blocks new assignment

# Errors

RightAuthorityStale

# Serialization

RightId, tagged right kind, interest ref, edition and source receipt

# Testing

**Proposed; NotRun.** No vote with reserved consent still returns qualified consent.
