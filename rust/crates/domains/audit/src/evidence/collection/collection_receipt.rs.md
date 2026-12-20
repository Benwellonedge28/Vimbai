<!-- Original scoped evidence collection receipt; planned design only, no implementation claimed. -->

# Ownership

This file owns binding an original audited collection operation to its durable result.

# Does not own

This file does not own mutating evidence after acceptance or allowing new work after revocation.

# Invariants

Retrieve same reference after lost reply; current authority still controls subsequent provisional collection.

# Integration

~~~text
Evidence-store outcome and original operation
   ↓
Original scoped evidence collection receipt
   ↓
Collection recovery
~~~

# Scalability

Index by engagement and original operation IDs.

# Determinism

Pin semantic request revision and accepted evidence reference.

# Resource safety

No duplicate append or foreign-scope receipt reveal.

# Errors

OutcomeUnknown, DuplicateConflict and RevocationBlocked differ.

# Serialization

Store scope, original operation and receipt ref with disposition.

# Testing

**Proposed; NotRun.** Commit one collection then lose response; resume retrieves one receipt and revocation blocks new finalization.
