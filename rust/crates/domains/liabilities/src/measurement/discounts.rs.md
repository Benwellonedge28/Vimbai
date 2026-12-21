<!-- Retain original contractual discount basis; planned design only, no implementation claimed. -->

# Ownership

This file owns retain original contractual discount basis for InstrumentTerms, currency and policy version.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

No unpaid projection treated as executed discount

# Integration

~~~text
Scoped InstrumentTerms, currency and policy version
   ↓
Retain original contractual discount basis
   ↓
Authorized discounts review
~~~

# Scalability

Index scoped discounts at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior discounts and history.

# Serialization

Versioned scope, InstrumentTerms, currency and policy version, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** Missing qualifying basis leaves exact schedule independent.
