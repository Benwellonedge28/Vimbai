<!-- Scoped recognized revenue proof; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify existing Accounting recognition evidence.

# Does not own

This file does not own posting, billing or receiving funds.

# Invariants

USD50 recognized remains one fact across service and profit-centre views; no posting receipt implied.

# Integration

~~~text
Independent recognized revenue and dimensions
   ↓
Scoped recognized revenue proof
   ↓
Department finance projection
~~~

# Scalability

Dedup by authoritative recognition ID.

# Determinism

Pin native currency, period and scope.

# Resource safety

Do not reinterpret bill approval as recognition.

# Errors

RecognitionUnverified.

# Serialization

Retain one owner reference and linked views.

# Testing

**Proposed; NotRun.** Display USD50 each role-view without doubling or posted status.
