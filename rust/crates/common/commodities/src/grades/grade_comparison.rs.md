<!-- Grade and quantity comparison; planned design only, no implementation claimed. -->

# Ownership

This file owns representing comparable measured quantity independently from quality grade compatibility.

# Does not own

This file does not own declaring grades equivalent or allocating inventory.

# Invariants

Quantities may be exactly comparable under same unit while grades remain distinct; do not infer interchangeability.

# Integration

~~~text
Qualified lot grade and quantity evidence
   ↓
Grade and quantity comparison
   ↓
Catalogue and inventory review
~~~

# Scalability

Process authorized lot pairs without loading full warehouse.

# Determinism

Pin unit and grade editions per lot.

# Resource safety

Reject missing source without changing grade assignment.

# Errors

SameQuantityDifferentGrade and UnknownGrade differ.

# Serialization

Record quantity compatibility and grade relationship as separate outcomes.

# Testing

**Proposed; NotRun.** Two 25 kg lots of different grades are quantity-comparable but noninterchangeable.
