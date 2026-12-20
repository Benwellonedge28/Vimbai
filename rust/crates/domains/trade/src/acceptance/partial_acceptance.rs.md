<!-- Commercial acceptance of a delivered subset; planned design only, no implementation claimed. -->

# Ownership

This file owns exact trade-line acceptance based on independent evidence.

# Does not own

This file does not own custody, clearance, physical movement or funds.

# Invariants

Dispatched, custody received, commercially accepted and held quantities remain separate. Accept only eligible subset linked to exact decision, never infer acceptance from receipt alone or use repeats to consume more units.

# Integration

~~~text
Qualified custody and independent decision
   ↓
Commercial acceptance of a delivered subset
   ↓
Trade status and scoped handoff
~~~

# Scalability

Page eligible evidence and retain residuals.

# Determinism

Pin shipment line, unit, revision and original receipt.

# Resource safety

No custody change, transfer or physical instructions.

# Errors

DecisionAbsent, UnitMismatch, QuantityExceedsReceipt.

# Serialization

Line and independent evidence refs, quantities and disposition.

# Testing

**Proposed; NotRun.** 10 dispatched, 8 received and 7 commercially accepted keeps 1 held and 2 unconfirmed.
