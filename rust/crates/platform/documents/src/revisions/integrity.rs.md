<!-- Content integrity evidence attribution; planned design only, no implementation claimed. -->

# Ownership

This file owns binding verified bytes to the scoped revision and explicit integrity claim.

# Does not own

This file does not own issuer authority, payment proof or signing policy.

# Invariants

Content agreement supports only the attributed integrity claim. It never establishes financial effect.

# Integration

~~~text
Immutable revision and approved verification port
   ↓
Content integrity evidence attribution
   ↓
Verification view
~~~

# Scalability

Stream within resource budget.

# Determinism

Use pinned established verification profile.

# Resource safety

Use established libraries without recording raw content in traces.

# Errors

IntegrityMismatch and PaymentProofMissing are independent.

# Serialization

Record scoped evidence ref and precisely qualified claim type.

# Testing

**Proposed; NotRun.** Matching R1 bytes without payment authority proves only integrity.
