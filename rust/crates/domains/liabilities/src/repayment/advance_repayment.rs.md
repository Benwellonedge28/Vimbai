<!-- Expose possible advance as independent evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns expose possible advance as independent evidence for ObservedReceipt, instrument scope and authority result.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

No future period reduction until allocation actually qualified

# Integration

~~~text
Scoped ObservedReceipt, instrument scope and authority result
   ↓
Expose possible advance as independent evidence
   ↓
Authorized advance repayment review
~~~

# Scalability

Index scoped advance repayment at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior advance repayment and history.

# Serialization

Versioned scope, ObservedReceipt, instrument scope and authority result, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** USD240 observed leaves coverage unapplied until proof.
