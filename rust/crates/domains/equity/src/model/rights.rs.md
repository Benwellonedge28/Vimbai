<!-- Represent proposed equity rights separately; planned design only, no implementation claimed. -->

# Ownership

This file owns rights terms and qualification status per equity interest.

# Does not own

This file does not own Book access or beneficial classification decisions.

# Invariants

Draft certificate or unconfirmed assignment confers no verified right

# Integration

~~~text
Class terms owner
   ↓
Represent proposed equity rights separately
   ↓
Authorized equity register
~~~

# Scalability

Read bounded rights bundles at chosen edition

# Determinism

Order by immutable RightId and recorded rev

# Resource safety

Do not materialize grants from draft

# Errors

RightUnconfirmed

# Serialization

RightId, interest ref, eligibility and evidence status

# Testing

**Proposed; NotRun.** Draft holder change yields no attached access rights.
