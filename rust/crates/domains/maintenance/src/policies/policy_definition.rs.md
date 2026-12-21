<!-- Define work-applicability policy; planned design only, no implementation claimed. -->

# Ownership

This file owns Represent effective edition and approval requirements.

# Does not own

This file does not own Manufacturer guidance or authorization.

# Invariants

Superseded edition stays readable but requires evaluation for current use

# Integration

~~~text
Qualified maintenance policy register
   ↓
Define work-applicability policy
   ↓
Planning evaluator
~~~

# Scalability

Page versions by policy ID

# Determinism

Bind edition and effective time

# Resource safety

No executing work from policy lookup

# Errors

Missing edition remains unknown

# Serialization

Policy ID, date range and requirements

# Testing

**Proposed; NotRun.** Old approved task retains history without adopting new edition
