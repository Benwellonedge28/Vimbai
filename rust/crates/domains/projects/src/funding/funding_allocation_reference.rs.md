<!-- Conditional funding evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve exact allocation and independently accepted amounts.

# Does not own

This file does not own disbursing funds or posting spend.

# Invariants

USD100 approved, USD60 independently accepted and USD40 conditional do not prove cash available.

# Integration

~~~text
Funding owner’s scope, acceptance and limits
   ↓
Conditional funding evidence
   ↓
Project finance read model
~~~

# Scalability

Partition scoped funding evidence.

# Determinism

Freeze amendment and denomination.

# Resource safety

Missing cash evidence never inferred from approval.

# Errors

FundingConditional, CashUnknown.

# Serialization

Share each amount role with receipt reference.

# Testing

**Proposed; NotRun.** Assert 100/60/40 and no expenditure from pending request.
