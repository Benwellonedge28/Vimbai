<!-- Pledge due versus donor receipt; planned design only, no implementation claimed. -->

# Ownership

This file owns classifying due, partially fulfilled and fully fulfilled pledge views.

# Does not own

This file does not own issuing payment evidence, recognition or posting.

# Invariants

Due without verified receipt remains outstanding. Partial fulfillment uses unique independently qualified receipts.

# Integration

~~~text
Pledge and matched receipts
   ↓
Pledge due versus donor receipt
   ↓
Donor acknowledgement review
~~~

# Scalability

Page receipts by scoped pledge ID.

# Determinism

Pin effective schedule terms and exact confirmed amounts.

# Resource safety

Do not replace original pledge or dispatch an acknowledgement from status reading.

# Errors

AwaitingEvidence, PartlyFulfilled and ReceiptConflict differ.

# Serialization

Store due and applied amount plus receipt/pledge identities independently.

# Testing

**Proposed; NotRun.** USD100 due without receipt shows USD100 open; USD30 verified leaves USD70 open.
