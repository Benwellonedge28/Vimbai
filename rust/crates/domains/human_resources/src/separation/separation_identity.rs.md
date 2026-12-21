<!-- Separate effective exit case identity; planned design only, no implementation claimed. -->

# Ownership

This file owns bind existing employee and scoped case/effective dates.

# Does not own

This file does not own creating settlement or reusing old offboarding proof.

# Invariants

Same display reason/date across workers does not join exits or transfer proof.

# Integration

~~~text
Original worker employment and scoped separation evidence
   ↓
Separate effective exit case identity
   ↓
Case integrity check
~~~

# Scalability

Index stable employment and original action.

# Determinism

Pin exact effective episode.

# Resource safety

No role or identity leaky lookup errors.

# Errors

ExitIdentityMismatch.

# Serialization

Store scoped original and link to approved exit proof only.

# Testing

**Proposed; NotRun.** Two similar events stay distinct and no inferred support effects.
