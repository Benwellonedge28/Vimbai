<!-- Create draft from document; planned design only, no implementation claimed. -->

# Ownership

This file owns Stage purchase candidate with source provenance.

# Does not own

This file does not own Receipt confirmation or publisher identity.

# Invariants

Extracted issuer label is never authoritative without verified scope

# Integration

~~~text
Documents and supplier identity source
   ↓
Create draft from document
   ↓
Purchase draft admission
~~~

# Scalability

Stream evidence metadata and bounded document reads

# Determinism

Identifier binds owner revision rather than display string

# Resource safety

No automatic posting after upload

# Errors

Conflicting or absent issuer proof blocks qualification

# Serialization

Book, source file ref, validated issuer and document number

# Testing

**Proposed; NotRun.** Same invoice number from distinct scoped issuers yields two drafts
