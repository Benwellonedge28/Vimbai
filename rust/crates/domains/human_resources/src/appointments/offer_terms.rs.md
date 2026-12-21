<!-- Original offered terms version; planned design only, no implementation claimed. -->

# Ownership

This file owns bind effective dates and proposed extension scope.

# Does not own

This file does not own activating new contract term implicitly.

# Invariants

Unaccepted extension retains original effective end regardless of shown revised end.

# Integration

~~~text
Current operative term and proposed offer version
   ↓
Original offered terms version
   ↓
Terms review
~~~

# Scalability

Page immutable versioned terms.

# Determinism

Pin exact scope and effective date basis.

# Resource safety

No time claims from pending offer.

# Errors

ExtensionUnaccepted.

# Serialization

Store original and proposed end dates independently.

# Testing

**Proposed; NotRun.** Pending extension doesn't qualify worked time past old end.
