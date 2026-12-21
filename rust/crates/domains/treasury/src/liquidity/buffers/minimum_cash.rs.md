<!-- Model policy threshold, not provider reserve; planned design only, no implementation claimed. -->

# Ownership

This file owns Advisory shortfall.

# Does not own

This file does not own Placing hold or freezing funds.

# Invariants

Threshold recorded separately from restricted balance and actual committed funds.

# Integration

~~~text
Approved threshold values
   ↓
Model policy threshold, not provider reserve
   ↓
Treasury planning
~~~

# Scalability

Page scope/currency.

# Determinism

Pin effective threshold.

# Resource safety

No mutation of availability.

# Errors

RuleUnqualified.

# Serialization

Native threshold and position.

# Testing

**Proposed; NotRun.** Restricted EUR not counted against USD available buffer.
