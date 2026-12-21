<!-- Effective-period containment; planned design only, no implementation claimed. -->

# Ownership

This file owns testing valid-time containment independently from knowledge time.

# Does not own

This file does not own publication or resolving competing jurisdictions.

# Invariants

Future-effective records are not active; later ingestion must not appear in an earlier knowledge view

# Integration

~~~text
Versioned record and two query cutoffs
   ↓
Effective-period containment
   ↓
Historical reader
~~~

# Scalability

Index both cutoffs and bound traversal

# Determinism

Use declared inclusive/exclusive edges

# Resource safety

Reject inverted intervals before lookup

# Errors

OutsidePeriod, NotYetKnown and InvalidInterval differ

# Serialization

Valid endpoints and recorded-at revision

# Testing

**Proposed; NotRun.** A release on March 1 effective April 1 is unknown February 28 and future-effective March 20.
