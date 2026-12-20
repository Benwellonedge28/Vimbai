<!-- Qualify distinct provider fee source; planned design only, no implementation claimed. -->

# Ownership

This file owns Expense candidate.

# Does not own

This file does not own Creating posted expense.

# Invariants

Explicit fee row required; gross-net alone is not authority.

# Integration

~~~text
Verified fee evidence
   ↓
Qualify distinct provider fee source
   ↓
Accounting proposal
~~~

# Scalability

Page candidate refs.

# Determinism

Pin fee amount/revision.

# Resource safety

No automatic journal.

# Errors

FeeProofMissing.

# Serialization

Exact Money and provider ID.

# Testing

**Proposed; NotRun.** USD5 candidate not posted until proof.
