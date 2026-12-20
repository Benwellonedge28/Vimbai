<!-- Dated notice validity; planned design only, no implementation claimed. -->

# Ownership

This file owns record approved notice interval separate from employment cessation.

# Does not own

This file does not own issuing exit pay or revoking access.

# Invariants

Future notice acknowledgment does not equal actual exit or final settlement.

# Integration

~~~text
Qualified notice and proposed effective date
   ↓
Dated notice validity
   ↓
Exit review
~~~

# Scalability

Page eligible notices by scope.

# Determinism

Pin effect date and separate recorded facts.

# Resource safety

No automatic scheduling of financial/contact steps.

# Errors

ExitUnconfirmed.

# Serialization

Store notice effective and actual exit proofs separately.

# Testing

**Proposed; NotRun.** Acknowledged future notice leaves access and final pay unchanged.
