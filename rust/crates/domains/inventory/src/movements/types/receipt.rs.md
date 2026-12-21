<!-- Qualified stock receipt; planned design only, no implementation claimed. -->

# Ownership

This file owns accepted receipt quantity and custody evidence.

# Does not own

This file does not own supplier liability.

# Invariants

Receipt increases on-hand only for owner-qualified acceptance.

# Integration

~~~text
Receiving evidence
   ↓
Qualified stock receipt
   ↓
Stock projection
~~~

# Scalability

Stream large receipt lines under one operation identity.

# Determinism

Canonicalize stable lines before totaling.

# Resource safety

Never count ordered or merely arrived figures as accepted.

# Errors

UnqualifiedAcceptance, ReceiptConflict.

# Serialization

Represent arrived and accepted quantities separately.

# Testing

**Proposed; NotRun.** Of 10 ordered and 8 arrived, only 7 become accepted on hand.
