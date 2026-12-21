<!-- Keep prepayment observation separate from allocation; planned design only, no implementation claimed. -->

# Ownership

This file owns keep prepayment observation separate from allocation for ReceiptRef, terms and applicable qualified scope.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

No automatic balance reduction or new payment

# Integration

~~~text
Scoped ReceiptRef, terms and applicable qualified scope
   ↓
Keep prepayment observation separate from allocation
   ↓
Authorized prepayment review
~~~

# Scalability

Index scoped prepayment at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior prepayment and history.

# Serialization

Versioned scope, ReceiptRef, terms and applicable qualified scope, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** USD240 observed waits for scoped component coverage.
