<!-- Detect invoice replay at obligation level; planned design only, no implementation claimed. -->

# Ownership

This file owns duplicate comparison for repeated liability evidence.

# Does not own

This file does not own vendor settlement or postings.

# Invariants

Matching scope plus source invoice identity/digest returns existing relation; changed digest routes to review

# Integration

~~~text
Invoice evidence store
   ↓
Detect invoice replay at obligation level
   ↓
Liability projection
~~~

# Scalability

Search indexed source and scoped invoice aliases

# Determinism

Do not compare only amount and observed timestamp

# Resource safety

No second amount consumed while review pending

# Errors

EvidenceConflict for changed bytes

# Serialization

SourceInvoiceId, Book, source supplier, content digest

# Testing

**Proposed; NotRun.** Same USD80 invoice imported twice leaves USD80 invoiced, USD20 unbilled.
