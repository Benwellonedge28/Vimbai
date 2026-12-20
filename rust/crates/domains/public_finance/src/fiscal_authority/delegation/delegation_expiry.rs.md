<!-- Expiry lineage; planned design only, no implementation claimed. -->

# Ownership

This file owns decision-time comparison against mandate expiry.

# Does not own

This file does not own disbursing funds, initiating payment, posting journals or replacing owner authority.

# Invariants

Expired authority cannot qualify a new action; retain original mandate for historical decision replays.

# Integration

~~~text
Delegation owner
   ↓
Expiry lineage
   ↓
Current authority validation and audit
~~~

# Scalability

Bound work by scoped records and stable continuation; no implicit total cap.

# Determinism

Pin Book, effective cut, configuration and owner evidence before evaluating.

# Resource safety

Use exact arithmetic, honor cancellation and preserve previous durable state.

# Errors

WrongScope, UnverifiedEvidence, Incomplete when corresponding qualification fails.

# Serialization

decision_at and expires_at in comparable time basis

# Testing

**Proposed; NotRun.** F1 existing decision keeps mandate after expiry; new same-role action blocked.
