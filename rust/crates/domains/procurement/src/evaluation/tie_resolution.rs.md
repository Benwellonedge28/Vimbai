<!-- Scoped equal-score tie handling; planned design only, no implementation claimed. -->

# Ownership

This file owns detect unresolved equal rankings.

# Does not own

This file does not own automatic award or unauthorized bid disclosure.

# Invariants

Two equally scored qualified bids without approved tie policy remain review required and both preserved.

# Integration

~~~text
Scoped evaluation edition, qualified bids and tie rule
   ↓
Scoped equal-score tie handling
   ↓
Award review
~~~

# Scalability

Compare bounded batches with faithful ordered output.

# Determinism

Stable sorting is presentation, not decision.

# Resource safety

Prevent bid values leaking before approved viewing time.

# Errors

TieUnresolved and NotAuthorized distinct.

# Serialization

Store references and tie rule edition, not re-ranked facts.

# Testing

**Proposed; NotRun.** Assert two retained and no unauthorized bid visibility or award.
