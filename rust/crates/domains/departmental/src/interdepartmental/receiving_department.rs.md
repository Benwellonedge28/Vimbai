<!-- Exact beneficiary identity qualification; planned design only, no implementation claimed. -->

# Ownership

This file owns identify permitted receiving department for check.

# Does not own

This file does not own creating beneficiary membership or altering roles.

# Invariants

Delivery evidence with wrong beneficiary cannot qualify against Q rev3 even at same counts.

# Integration

~~~text
Approved service revision and stable Book/department
   ↓
Exact beneficiary identity qualification
   ↓
Acceptance pairing
~~~

# Scalability

Index verified recipients by exact scope.

# Determinism

Pin request edition and beneficiary ID.

# Resource safety

No lookup against display labels/other Books.

# Errors

BeneficiaryMismatch.

# Serialization

Record expected and approved observed IDs securely.

# Testing

**Proposed; NotRun.** Wrong beneficiary with same quantity leaves original accepted count.
