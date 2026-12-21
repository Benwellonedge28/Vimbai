<!-- Qualify supplier document identity; planned design only, no implementation claimed. -->

# Ownership

This file owns Bind source document number to its issuer and Book.

# Does not own

This file does not own Supplier ID issuance or approval.

# Invariants

Identical supplier label and invoice number in two Books remain distinct

# Integration

~~~text
Identity and document provenance
   ↓
Qualify supplier document identity
   ↓
Purchase ingestion
~~~

# Scalability

Index by stable Book, issuer and document key

# Determinism

Canonicalize only owner-approved document semantics

# Resource safety

No lookup by cross-Book display label

# Errors

Ambiguous issuer blocks matching

# Serialization

Issuer ID, Book, source edition and document reference

# Testing

**Proposed; NotRun.** Market Supply and duplicate number across Books stay separate
