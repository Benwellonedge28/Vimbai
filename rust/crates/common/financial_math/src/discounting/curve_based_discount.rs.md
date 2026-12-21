<!-- Curve discount evaluation; planned design only, no implementation claimed. -->

# Ownership

This file owns applying a qualified discount factor to an exact amount.

# Does not own

This file does not own curve selection, foreign exchange or Accounting recognition.

# Invariants

A missing point is not factor one. The undiscounted zero-period factor is identity only when the eligible curve context explicitly covers it.

# Integration

~~~text
Qualified factor and cash flow
   ↓
Curve discount evaluation
   ↓
Present-value fold
~~~

# Scalability

Evaluate sequentially in bounded pages with no business cardinality cap.

# Determinism

Apply declared precision after multiplication at the specified boundary.

# Resource safety

Reject mixed-currency inputs before summing; do not publish a partial total as complete.

# Errors

MissingFactor, CurrencyMismatch and PrecisionUnsupported are distinct.

# Serialization

Record flow identity, currency, factor/reference and result precision.

# Testing

**Proposed; NotRun.** For qualified -USD100 at zero and +USD110 one period later discounted by 10/11, expect USD0; missing future factor is incomplete.
