<!-- Provider acceptance remains unconfirmed; planned design only, no implementation claimed. -->

# Ownership

This file owns normalizing positive acknowledgment for a precise send attempt.

# Does not own

This file does not own proving recipient delivery, reading or choosing fallback.

# Invariants

Provider acceptance alone qualifies AcceptedUnconfirmed, not confirmed delivery.

# Integration

~~~text
Provider-adapter attempt evidence
   ↓
Provider acceptance remains unconfirmed
   ↓
Delivery projection
~~~

# Scalability

Page status history by attempt.

# Determinism

Pin adapter mapping version and correlation fields.

# Resource safety

Hide address and unrelated recipient refs.

# Errors

ProviderEvidenceMismatch differs from AcceptedUnconfirmed.

# Serialization

Record acknowledgment and confirmation as separate evidence.

# Testing

**Proposed; NotRun.** Provider accepts without delivery confirmation; remain AcceptedUnconfirmed.
