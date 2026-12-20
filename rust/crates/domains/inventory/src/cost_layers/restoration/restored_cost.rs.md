<!-- Restored original cost; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify exact restoration basis.

# Does not own

This file does not own financial posting or current item pricing.

# Invariants

Two returned units from USD3 source layer restore USD6 basis; USD4 current selling price irrelevant.

# Integration

~~~text
Original issue allocations and qualified return receipt
   ↓
Restored original cost
   ↓
Costing/Accounting consumers
~~~

# Scalability

Batch independently by original issue layer.

# Determinism

Freeze source lot, native amount and currency.

# Resource safety

Missing proof leaves valuation unresolved without deleting physical history.

# Errors

MissingLayer and CurrencyMismatch differ.

# Serialization

Retain original receipt, quantity and cost IDs.

# Testing

**Proposed; NotRun.** Assert USD6 and no automatic journal.
