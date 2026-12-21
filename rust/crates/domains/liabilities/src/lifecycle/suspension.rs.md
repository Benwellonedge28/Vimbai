<!-- Record proposed suspension at immutable cut; planned design only, no implementation claimed. -->

# Ownership

This file owns record proposed suspension at immutable cut for SuspensionOp, policy ref and effective date.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

Not a waiver or extinguishment without separate qualification

# Integration

~~~text
Scoped SuspensionOp, policy ref and effective date
   ↓
Record proposed suspension at immutable cut
   ↓
Authorized suspension review
~~~

# Scalability

Index scoped suspension at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior suspension and history.

# Serialization

Versioned scope, SuspensionOp, policy ref and effective date, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** Backdated revision does not edit earlier report.
