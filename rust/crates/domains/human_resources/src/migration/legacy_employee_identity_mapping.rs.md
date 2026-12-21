<!-- Scoped legacy worker crosswalk; planned design only, no implementation claimed. -->

# Ownership

This file owns map original worker stable identity without merging.

# Does not own

This file does not own creating identity credentials or changing historical assignments.

# Invariants

Same display name across Books never merges source identities.

# Integration

~~~text
Legacy worker ID and approved Book crosswalk
   ↓
Scoped legacy worker crosswalk
   ↓
Authorized migration staging
~~~

# Scalability

Stream each Book independently.

# Determinism

Pin crosswalk and origin revision.

# Resource safety

Do not stage cross-scope alias where evidence absent.

# Errors

AmbiguousIdentity and ScopeMismatch.

# Serialization

Keep source/target stable references and mapping edition.

# Testing

**Proposed; NotRun.** Migrate equal names in two Books and retain two identities.
