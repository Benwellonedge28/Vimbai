<!-- Qualified payment-status evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns classifying observed provider evidence linked to a subscription payment attempt.

# Does not own

This file does not own executing a charge, recognizing revenue or granting Book access.

# Invariants

Local paid label alone stays unresolved; exact replay cannot increment qualified proof and conflicting evidence stays pending review.

# Integration

~~~text
Local attempt and qualified provider observation
   ↓
Qualified payment-status evidence
   ↓
Subscription eligibility
~~~

# Scalability

Index immutable evidence by provider and attempt scope.

# Determinism

Freeze upstream evidence revision and relevant offer details.

# Resource safety

Store evidence refs without payment credentials.

# Errors

Unverified, EvidenceConflict and Qualified are distinct.

# Serialization

Record attempt, scope, exact amount and provider evidence ref.

# Testing

**Proposed; NotRun.** A local paid record with no provider proof grants nothing; exact proof replay has one effect.
