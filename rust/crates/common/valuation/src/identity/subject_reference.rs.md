<!-- Valuation subject identity; planned design only, no implementation claimed. -->

# Ownership

This file owns binding exact asset and custodian references for one valuation.

# Does not own

This file does not own custody operations or legal title decisions.

# Invariants

Equal measured value cannot substitute differently scoped assets. Exact custodian and subject references qualify independently.

# Integration

~~~text
Asset owner and qualified custody evidence
   ↓
Valuation subject identity
   ↓
Valuation request validation
~~~

# Scalability

Page authorized asset references by scope.

# Determinism

Pin source identity, custody edition and cutoff.

# Resource safety

Reject foreign evidence before showing subject details.

# Errors

UnknownSubject, CustodyMismatch and ScopeDenied differ.

# Serialization

Store qualified Asset ID, opaque custodian ref and source revision.

# Testing

**Proposed; NotRun.** Two assets of equal assessed amount with different custody records cannot substitute.
