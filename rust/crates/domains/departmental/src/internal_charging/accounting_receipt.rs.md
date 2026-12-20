<!-- Internal charging posting boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify Accounting and Ledger owner references.

# Does not own

This file does not own posting journal or approving service acceptance.

# Invariants

6 accepted × USD2.50 = USD15 eligible draft only; draft Accounting journal is not posting.

# Integration

~~~text
Qualified service receipt and approved rate; independent Ledger result
   ↓
Internal charging posting boundary
   ↓
Charge read model
~~~

# Scalability

Read proofs per exact approved charge ID.

# Determinism

Pin currency, policy and owner scope.

# Resource safety

No amount-only cross-Book matching.

# Errors

PostingUnverified, ScopeMismatch.

# Serialization

Retain draft and durable posting separately.

# Testing

**Proposed; NotRun.** Supply USD15 draft without committed proof and preserve unresolved posting.
