<!-- Sales contract: customer response; planned design only, no implementation claimed. -->

# Ownership

This file owns Relate buyer response to issued offer.

# Does not own

This file does not own Buyer identity issuance.

# Invariants

Old and new offer responses do not replace each other

# Integration

~~~text
Customer evidence and quote revision
   ↓
Sales contract: customer response
   ↓
Acceptance review
~~~

# Scalability

Page responses by unique IDs

# Determinism

Fixed evidence received time and version

# Resource safety

Restrict response visibility by Book

# Errors

Wrong buyer remains unresolved

# Serialization

Issuer, response ID and semantic disposition

# Testing

**Proposed; NotRun.** V1 accepted while V2 response missing remains separate
