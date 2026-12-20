<!-- Verify operative exact terms; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify worker term evidence at specified effective date.

# Does not own

This file does not own unilaterally extending contract.

# Invariants

Proposed extension does not overlap closed term as operative evidence absent acceptance.

# Integration

~~~text
Original contract, offer and acceptance receipt if available
   ↓
Verify operative exact terms
   ↓
Term validation
~~~

# Scalability

Resolve scoped terms by immutable identity.

# Determinism

Verify exact governing revision and permitted effective date.

# Resource safety

No assumption from future start/end field.

# Errors

ExtensionUnaccepted.

# Serialization

Keep original operative end and candidate proposal ref.

# Testing

**Proposed; NotRun.** Later hours remain unqualified under unaccepted extension.
