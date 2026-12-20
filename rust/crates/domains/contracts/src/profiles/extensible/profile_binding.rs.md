<!-- Explicit contract profile binding; planned design only, no implementation claimed. -->

# Ownership

This file owns authorized profile resolution for scoped draft eligibility.

# Does not own

This file does not own granting execution entitlement.

# Invariants

Unsupported Book-profile mapping stays unresolved; known informal profile only enables applicable draft work

# Integration

~~~text
Book profile registry and actor policy
   ↓
Explicit contract profile binding
   ↓
Draft admission
~~~

# Scalability

index exact product and profile revision

# Determinism

pin authorised mapping edition

# Resource safety

do not fallback from unknown Hustle Book profile

# Errors

ProfileUnresolved, DraftDenied

# Serialization

typed profile ID and eligibility outcome

# Testing

**Proposed; NotRun.** Unmapped Hustle→Sole Trader blocked; supported personal informal draft only.
