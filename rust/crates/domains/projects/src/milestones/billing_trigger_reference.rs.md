<!-- Billing trigger evidence only; planned design only, no implementation claimed. -->

# Ownership

This file owns carry scoped milestone acceptance as possible billing input.

# Does not own

This file does not own issuing invoices or posting.

# Invariants

Three dispatched, two accepted, one conditional cannot support unconditional billing trigger.

# Integration

~~~text
Qualified acceptance scope and billing policy reference
   ↓
Billing trigger evidence only
   ↓
Commercial review
~~~

# Scalability

Resolve scoped acceptance sets.

# Determinism

Pin policy and receipt revisions.

# Resource safety

No money effects on reference creation.

# Errors

BillingBasisUnqualified.

# Serialization

Serialize allowed scope and receipt refs, no posted field.

# Testing

**Proposed; NotRun.** Missing conditional proof holds full billing trigger.
