<!-- Qualify optional reporting currency explicitly; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify optional reporting currency explicitly for FunctionalCurrencyRef, report cut and approved quote.

# Does not own

This file does not own payment execution, physical control, Accounting recognition or Ledger posting.

# Invariants

No identity conversions across different currency pairs

# Integration

~~~text
Scoped FunctionalCurrencyRef, report cut and approved quote
   ↓
Qualify optional reporting currency explicitly
   ↓
Authorized functional currency reference view
~~~

# Scalability

Use bounded pages and a scoped functional currency reference index pinned to the requested cutoff.

# Determinism

Freeze exact identities, authority and source editions; preserve original operation semantics.

# Resource safety

Check current reader authorization and each evidence scope before dereferencing.

# Errors

EvidenceMissing or RevisionConflict retains original functional currency reference unchanged.

# Serialization

Versioned scope, FunctionalCurrencyRef, report cut and approved quote, provenance and disjoint qualification status.

# Testing

**Proposed; NotRun.** Missing approved rate shows translated amount unavailable.
