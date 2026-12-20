<!-- Recipient-qualified courier evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns acceptance of exact parcel subset by qualified actor.

# Does not own

This file does not own route instructions, restock or refund.

# Invariants

Photo/coordinate plus attempt is not proof; verified acceptance for three of four leaves fourth outside accepted set.

# Integration

~~~text
Recipient authorization and parcel receipt
   ↓
Recipient-qualified courier evidence
   ↓
Delivery projection
~~~

# Scalability

Page by shipment membership.

# Determinism

Pin exact parcel identities and receipt edition.

# Resource safety

Do not expose raw imagery unnecessarily.

# Errors

RecipientUnverified and PartialAcceptance.

# Serialization

Store accepted subset and proof refs, not imagery in default output.

# Testing

**Proposed; NotRun.** Verify three accepted and fourth separate with no refund.
