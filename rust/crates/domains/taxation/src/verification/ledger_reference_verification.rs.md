<!-- Tax outcome versus qualified posted receipt; planned design only, no implementation claimed. -->

# Ownership

This file owns checking exact original operation and ledger receipt before projecting Posted.

# Does not own

This file does not own creating journals or interpreting financial recognition rules.

# Invariants

Assessment, filing and qualified posting evidence are distinct. Losing a reply requires original lookup, not a second posting.

# Integration

~~~text
Original tax event and Ledger Services receipt
   ↓
Tax outcome versus qualified posted receipt
   ↓
Tax status reader
~~~

# Scalability

Query exact scoped original operation.

# Determinism

Freeze original assessment edition and receipt identity.

# Resource safety

No rerun of posting from topology or status.

# Errors

NoReceipt, ScopedReceiptMismatch and VerifiedPosted differ.

# Serialization

Hold assessment, filing and durable receipt evidence independently.

# Testing

**Proposed; NotRun.** USD10 assessed and filed without receipt cannot display Posted.
