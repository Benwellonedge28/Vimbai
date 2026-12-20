<!-- Settlement state from qualified evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns projecting acknowledged, partially paid and fully settled status.

# Does not own

This file does not own initiating settlement or issuing creditor waivers.

# Invariants

A requested payment and locally reassigned status do not settle obligations. Qualified settlement matches original scope and basis.

# Integration

~~~text
Existing settlement record and verified observed receipts
   ↓
Settlement state from qualified evidence
   ↓
Dissolution status
~~~

# Scalability

Page accrued receipts by exact settlement scope.

# Determinism

Pin receipt revision and cutoff.

# Resource safety

No external service calls from view generation.

# Errors

Unknown, Partial and Settled are distinct.

# Serialization

Store observed and outstanding exact values and typed finality.

# Testing

**Proposed; NotRun.** With USD2,500 confirmed of USD3,000, display partial and USD500 outstanding.
