<!-- Preserve initial instrument terms and dates; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve initial instrument terms and dates for InstrumentId, TermsRevision and lender evidence.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

Estimated schedule cannot replace approved irregular dates

# Integration

~~~text
Scoped InstrumentId, TermsRevision and lender evidence
   ↓
Preserve initial instrument terms and dates
   ↓
Authorized origination review
~~~

# Scalability

Index scoped origination at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior origination and history.

# Serialization

Versioned scope, InstrumentId, TermsRevision and lender evidence, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** USD150/250/600 planned dates remain.
