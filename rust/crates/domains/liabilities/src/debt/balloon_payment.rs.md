<!-- Represent terminal installment as scheduled only; planned design only, no implementation claimed. -->

# Ownership

This file owns represent terminal installment as scheduled only for InstrumentRef, final due date and exact Money.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

Due amount cannot confirm collection or payment

# Integration

~~~text
Scoped InstrumentRef, final due date and exact Money
   ↓
Represent terminal installment as scheduled only
   ↓
Authorized balloon payment review
~~~

# Scalability

Index scoped balloon payment at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior balloon payment and history.

# Serialization

Versioned scope, InstrumentRef, final due date and exact Money, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** Approved USD600 final installment is still expected.
