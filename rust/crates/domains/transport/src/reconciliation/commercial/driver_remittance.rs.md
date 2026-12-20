<!-- Exact scoped collection/remittance comparison; planned design only, no implementation claimed. -->

# Ownership

This file owns compute independently witnessed remittance gap.

# Does not own

This file does not own authorizing collection or booking shortfall.

# Invariants

Actual collection USD12 less witnessed remittance USD8 yields gap USD4, not expected-fare USD12 residual.

# Integration

~~~text
Qualified cash and remittance owner receipts under one cut
   ↓
Exact scoped collection/remittance comparison
   ↓
Exception review
~~~

# Scalability

Match only same-authority currency slices.

# Determinism

Different cuts yield comparison unavailable.

# Resource safety

No posting, accusation or cash instruction from mismatch.

# Errors

CutIncompatible and RemittanceMissing.

# Serialization

Store exact owner proofs and typed gap.

# Testing

**Proposed; NotRun.** Verify USD4 on matched cut and unknown on removed proof.
