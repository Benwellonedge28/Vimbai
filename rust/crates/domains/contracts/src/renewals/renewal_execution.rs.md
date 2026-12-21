<!-- Renewal notice versus operative successor; planned design only, no implementation claimed. -->

# Ownership

This file owns exact transition to a qualified successor.

# Does not own

This file does not own sending notices, inferring assent or recognizing revenue.

# Invariants

A notification attempt is not consent. Require verified operative option, exact terms, required assent and accepted dates to qualify successor. Attempts remain historical after expiry. Competing renewals cannot both advance one predecessor.

# Integration

~~~text
Versioned option, terms and consent
   ↓
Renewal notice versus operative successor
   ↓
Lifecycle and obligation projection
~~~

# Scalability

Find cases at fixed expiration cut, not inferred notification coverage.

# Determinism

Pin predecessor, owner cutoff and original operation.

# Resource safety

Require guarded transition and resolve unknown reply before retry.

# Errors

RenewalUnresolved, ConsentMissing, RevisionConflict.

# Serialization

Original/successor editions, case, attempt and agreement references.

# Testing

**Proposed; NotRun.** Notice before deadline and no required assent yields no successor; retry keeps original history.
