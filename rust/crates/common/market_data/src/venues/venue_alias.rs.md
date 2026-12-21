<!-- Venue-qualified alias lookup; planned design only, no implementation claimed. -->

# Ownership

This file owns resolving source venue aliases to exact stable venue identities.

# Does not own

This file does not own validating issuer price or instrument rights.

# Invariants

Do not choose first when a venue alias is ambiguous for the pinned venue edition. The unsupplied venue remains unsupplied.

# Integration

~~~text
Source venue reference and authorized registry
   ↓
Venue-qualified alias lookup
   ↓
Instrument quote resolver
~~~

# Scalability

Page matches by scope and stable code.

# Determinism

Pin alias edition and effective interval.

# Resource safety

Do not expose licensed venue metadata beyond scope.

# Errors

UnknownVenue, AmbiguousAlias and MissingVenue differ.

# Serialization

Store original alias, source, registry edition and resolved ID only on qualification.

# Testing

**Proposed; NotRun.** Ticker ABC with no venue across two issuers must remain ambiguous.
