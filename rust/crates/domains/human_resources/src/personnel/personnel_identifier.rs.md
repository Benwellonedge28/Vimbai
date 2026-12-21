<!-- Protected stable personnel identity; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify lawful scoped personnel reference independently of alias.

# Does not own

This file does not own exposing PII or assigning access.

# Invariants

Same name across Books never relates identities automatically.

# Integration

~~~text
Authorized current identity lookup keyed by opaque holder ID
   ↓
Protected stable personnel identity
   ↓
Personnel read
~~~

# Scalability

Index authorized Book scope first.

# Determinism

Use exact original canonical reference.

# Resource safety

Block alternate-scope existence disclosure.

# Errors

UnknownIdentity, ScopeDenied.

# Serialization

Keep only permitted opaque ID in projections.

# Testing

**Proposed; NotRun.** Same-name fixture across Books stays isolated.
