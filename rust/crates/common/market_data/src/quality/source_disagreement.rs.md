<!-- Conflicting source evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns recording independent incomparable or disagreeing observations for review.

# Does not own

This file does not own choosing a default market observation or resolving provider contract.

# Invariants

Keep both evidence records and distinguish same-sequence collisions from independently identified observations. No fabricated mean resolves either.

# Integration

~~~text
Qualified source refs with comparison scope
   ↓
Conflicting source evidence
   ↓
Quality assessment
~~~

# Scalability

Stream comparable groups by instrument and observation cutoff.

# Determinism

Freeze market, instrument and source editions.

# Resource safety

No unrelated licensed record details appear in diagnostics.

# Errors

ScopeMismatch, ConflictingSequence and Disagreement differ.

# Serialization

Persist compared refs and typed cause independently from normalized prices.

# Testing

**Proposed; NotRun.** Two payloads sharing provider sequence/end time but different prices keep both provenance records and no qualified replacement.
