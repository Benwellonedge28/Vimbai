<!-- Exact population variance; planned design only, no implementation claimed. -->

# Ownership

This file owns population variance of eligible same-unit observations.

# Does not own

This file does not own sample variance or financial interpretation.

# Invariants

Divide the squared-deviation sum by the population count, not n−1; empty is undefined

# Integration

~~~text
Qualified typed sample
   ↓
Exact population variance
   ↓
Descriptive result reader
~~~

# Scalability

Use streamed exact accumulators subject to budget

# Determinism

A frozen eligible set yields the same rational under reordering

# Resource safety

Check arithmetic and resource exhaustion

# Errors

Empty, IncompatibleUnit and BudgetExceeded are separate

# Serialization

Exact rational, squared unit and count

# Testing

**Proposed; NotRun.** [1, 3, 5] yields 8/3 in squared units; the empty population is undefined.
