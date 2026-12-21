<!-- Separate acquisition valuation and actual posting; planned design only, no implementation claimed. -->

# Ownership

This file owns separate acquisition valuation and actual posting for ReceiptBasisRef, scoped costs and Accounting proof.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

Candidate costs cannot establish Ledger outcome

# Integration

~~~text
Scoped ReceiptBasisRef, scoped costs and Accounting proof
   ↓
Separate acquisition valuation and actual posting
   ↓
Authorized acquisition cost review
~~~

# Scalability

Index scoped acquisition cost at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior acquisition cost and history.

# Serialization

Versioned scope, ReceiptBasisRef, scoped costs and Accounting proof, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** Accepted stock purchase basis remains unposted until verified.
