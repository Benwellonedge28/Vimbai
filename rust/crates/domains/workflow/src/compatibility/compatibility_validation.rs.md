<!-- Cutover receipt-level compatibility; planned design only, no implementation claimed. -->

# Ownership

This file owns verify imported administrative trace against old owner proofs.

# Does not own

This file does not own executing imported fixture payload.

# Invariants

Equal completed counts with mismatched receipts fail cutover.

# Integration

~~~text
Original and candidate status snapshots plus receipts
   ↓
Cutover receipt-level compatibility
   ↓
Migration review
~~~

# Scalability

Compare by stable scoped IDs in bounded pages.

# Determinism

Pin mapping and owner editions.

# Resource safety

Keep unsupported executable content inert.

# Errors

ReceiptMismatch, UnsupportedContent.

# Serialization

Retain original/candidate evidence refs separately.

# Testing

**Proposed; NotRun.** Swap one proof with same counts; block activation.
