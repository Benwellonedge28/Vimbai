<!-- Allocation reversal lineage; planned design only, no implementation claimed. -->

# Ownership

This file owns recording qualified correction against original application.

# Does not own

This file does not own refund or posting execution.

# Invariants

Observed receipt alone leaves balance unchanged; reverse only an identified qualified application, never a raw receipt.

# Integration

~~~text
Approved correction and applied receipt
   ↓
Allocation reversal lineage
   ↓
Open-item view
~~~

# Scalability

Index original application and page its corrections.

# Determinism

Pin item, currency and correction operation.

# Resource safety

Never rewrite original history.

# Errors

MissingAllocation and OverReversal differ from replay.

# Serialization

Record exact amount and both operation IDs.

# Testing

**Proposed; NotRun.** USD100→USD70 on application; USD5 reversal yields USD75 once.
