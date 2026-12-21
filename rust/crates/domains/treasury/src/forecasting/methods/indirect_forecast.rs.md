<!-- Track accrual-to-cash adjustments; planned design only, no implementation claimed. -->

# Ownership

This file owns Traceable scenario bridge.

# Does not own

This file does not own Posting journal.

# Invariants

Missing qualified working-capital adjustment leaves bridge partial.

# Integration

~~~text
Approved modeled accrual baseline
   ↓
Track accrual-to-cash adjustments
   ↓
Planning
~~~

# Scalability

Page components.

# Determinism

Pin reconciled adjustment rules.

# Resource safety

No unexplained plug.

# Errors

BridgeIncomplete.

# Serialization

Accrual baseline and modeled adjustments.

# Testing

**Proposed; NotRun.** Expected inflow has no actual-cash effect.
