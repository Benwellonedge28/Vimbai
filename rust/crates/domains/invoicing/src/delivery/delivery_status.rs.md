<!-- Invoice render is not receipt by recipient; planned design only, no implementation claimed. -->

# Ownership

This file owns delivery proof projection from exact edition and scoped recipient.

# Does not own

This file does not own rendering, dispatching messages, or numbering.

# Invariants

Generated output establishes no transmission or receipt. Qualified delivery requires independent channel evidence for intended recipient and issued edition. Imported copies stay copies; historical evidence cannot authorize new disclosure.

# Integration

~~~text
Generated edition and channel evidence
   ↓
Invoice render is not receipt by recipient
   ↓
Delivery status readers
~~~

# Scalability

Page events by recipient/edition cut.

# Determinism

Resolve pinned scope and cutoff, not upload time.

# Resource safety

No communications or exposure under denied scope.

# Errors

DispatchUnverified, EditionMismatch, RecipientMismatch.

# Serialization

Issue edition and separate delivery receipts/state.

# Testing

**Proposed; NotRun.** Rendered invoice remains Generated without an appropriate recipient receipt.
