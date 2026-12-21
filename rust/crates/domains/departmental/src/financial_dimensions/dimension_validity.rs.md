<!-- Unknown mapping fails before new request; planned design only, no implementation claimed. -->

# Ownership

This file owns validate acceptable dimension at applicable date.

# Does not own

This file does not own retroactive journal recoding.

# Invariants

Closed/inapplicable interval cannot qualify new request; prior posted dimension unaffected.

# Integration

~~~text
Qualified dimensions and transaction date
   ↓
Unknown mapping fails before new request
   ↓
Request preflight
~~~

# Scalability

Page exact interval sets.

# Determinism

Use half-open scoped validity and map edition.

# Resource safety

Do not silently select latest mapping.

# Errors

MappingOutOfTerm, MappingUnknown.

# Serialization

Record typed eligibility and qualified dimension ref.

# Testing

**Proposed; NotRun.** Unmapped new date refuses and earlier posted record unchanged.
