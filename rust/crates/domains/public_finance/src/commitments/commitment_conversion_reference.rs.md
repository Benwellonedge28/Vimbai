<!-- Movement from commitment to spent; planned design only, no implementation claimed. -->

# Ownership

This file owns recording one released commitment slice against independently confirmed eligible spend evidence.

# Does not own

This file does not own posting, paying or adding a new reservation.

# Invariants

Conversion moves the same verified amount from committed to spent; it does not deduct it twice. Unknown effect stays unresolved.

# Integration

~~~text
Original commitment slice and owner spend evidence
   ↓
Movement from commitment to spent
   ↓
Budget control reconciliation
~~~

# Scalability

Index slices by source and operation.

# Determinism

Pin epoch, basis and exact original amounts.

# Resource safety

Do not issue a second spend from reconciliation.

# Errors

WrongCommitment, AlreadyApplied and ReceiptMissing differ.

# Serialization

Store commitment, resulting spent allocation and receipt refs.

# Testing

**Proposed; NotRun.** USD100 authorized and USD70 committed leaves USD30 available after moving USD30 from committed to spent.
