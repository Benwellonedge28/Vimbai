<!-- Partnership residual rounding parity; planned design only, no implementation claimed. -->

# Ownership

This file owns checking exact conservation of approved distribution across scoped shares.

# Does not own

This file does not own setting share ratios, authorizing disbursement or writing journals.

# Invariants

Rounded shares sum to the declared amount; stable residual rule, not arrival order, assigns cent differences.

# Integration

~~~text
Approved ratios and exact allocation result
   ↓
Partnership residual rounding parity
   ↓
Partnership reconciliation
~~~

# Scalability

Page shares and use bounded exact accumulators.

# Determinism

Pin ratio edition and stable tie order.

# Resource safety

Reject incomplete set rather than invent coverage.

# Errors

Unbalanced, MissingRatios and PrecisionUnsupported differ.

# Serialization

Record exact pre-round amounts and post-round adjustments by partner ID.

# Testing

**Proposed; NotRun.** Allocate USD100.01 equally; permuting inputs preserves residual recipient and exact sum.
