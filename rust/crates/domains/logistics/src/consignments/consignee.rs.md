<!-- Consignee identity reference separate from user label; planned design only, no implementation claimed. -->

# Ownership

This file owns consignee identity reference separate from user label.

# Does not own

This file does not own financial posting, physical procedures or unrelated owner effects.

# Invariants

Do not infer current pickup from recipient assignment.

# Integration

~~~text
Qualified logistics evidence for consignee
   ↓
Consignee identity reference separate from user label
   ↓
Scoped consignments reader
~~~

# Scalability

Read the scoped consignee references by stable identity in bounded batches.

# Determinism

Freeze the scoped native IDs and version governing consignee and preserve the original cut.

# Resource safety

Refuse missing scope before adding or exposing consignee evidence.

# Errors

MissingConsigneeEvidence, ScopeMismatch.

# Serialization

Encode consignee identity reference separate from user label with distinct owner identity and cut references.

# Testing

**Proposed; NotRun.** Consignee mapped while carrier confirmation remains unknown.
