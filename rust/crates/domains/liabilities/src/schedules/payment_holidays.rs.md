<!-- Track term exceptions as approved evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns track term exceptions as approved evidence for HolidayTermsRef and affected scoped installments.

# Does not own

This file does not own payment execution, physical control, Accounting recognition or Ledger posting.

# Invariants

Exception candidate may not silently postpone active due date

# Integration

~~~text
Scoped HolidayTermsRef and affected scoped installments
   ↓
Track term exceptions as approved evidence
   ↓
Authorized payment holidays view
~~~

# Scalability

Use bounded pages and a scoped payment holidays index pinned to the requested cutoff.

# Determinism

Freeze exact identities, authority and source editions; preserve original operation semantics.

# Resource safety

Check current reader authorization and each evidence scope before dereferencing.

# Errors

EvidenceMissing or RevisionConflict retains original payment holidays unchanged.

# Serialization

Versioned scope, HolidayTermsRef and affected scoped installments, provenance and disjoint qualification status.

# Testing

**Proposed; NotRun.** Historical origination dates remain visible after revised edition.
