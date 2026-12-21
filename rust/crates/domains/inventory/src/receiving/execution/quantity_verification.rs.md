<!-- Qualify observed receipt quantity; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify observed receipt quantity for ArrivalRef, verified units and discrepancy status.

# Does not own

This file does not own equipment control, physical procedures, accounting, or Ledger posting.

# Invariants

Verification does not set released, costed or posted

# Integration

~~~text
Scoped ArrivalRef, verified units and discrepancy status
   ↓
Qualify observed receipt quantity
   ↓
Authorized quantity verification view
~~~

# Scalability

Index by scoped quantity verification key and bounded cursor; keep complete history.

# Determinism

Use exact identity and fixed source revisions for quantity verification.

# Resource safety

Validate Book scope before external joins; retain only authorized evidence.

# Errors

EvidenceMissing or RevisionConflict leaves original authoritative records unchanged.

# Serialization

Book scope, ArrivalRef, verified units and discrepancy status, observed cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Measured eight cannot inflate to ordered ten.
