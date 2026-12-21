<!-- Apply eligible principal from independent settlement; planned design only, no implementation claimed. -->

# Ownership

This file owns bounded allocation against existing principal.

# Does not own

This file does not own payment initiation or Ledger commitment.

# Invariants

Use original observed payment and independently authorized principal allocation, never the whole cash amount by default

# Integration

~~~text
Banking evidence and allocation authority
   ↓
Apply eligible principal from independent settlement
   ↓
Liability balance projection
~~~

# Scalability

Index consumption per payment and component

# Determinism

Replay identical evidence-bound operation as original

# Resource safety

No over-consumption; wrong recipient conflicts

# Errors

AllocationConflict and PaymentEvidenceMissing

# Serialization

PaymentEvidenceId, principal amount, currency, liability revision

# Testing

**Proposed; NotRun.** USD240 observed and USD200 approved principal yields USD800 principal remaining once.
