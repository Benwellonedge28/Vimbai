<!-- Donation evidence versus ledger posting; planned design only, no implementation claimed. -->

# Ownership

This file owns linking observed donation facts to independently qualified Accounting and Ledger evidence.

# Does not own

This file does not own classifying accounting recognition, posting or moving funds.

# Invariants

Confirmed funds are not a posted donation. Lost posting reply resolves original operation, never another effect.

# Integration

~~~text
Donor settlement evidence and scoped owner receipts
   ↓
Donation evidence versus ledger posting
   ↓
NPO status projection
~~~

# Scalability

Use exact scoped refs and page review queue.

# Determinism

Pin event and original ledger intent identity.

# Resource safety

No write or retry on status-only reconciliation.

# Errors

RecognitionPending, PostingUnknown and ReceiptConflict differ.

# Serialization

Store source receipt, recognition decision and ledger outcome separately.

# Testing

**Proposed; NotRun.** USD30 observed with no recognition stays unposted; lost confirmed reply resolves one posting.
