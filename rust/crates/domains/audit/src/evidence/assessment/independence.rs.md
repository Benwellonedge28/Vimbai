<!-- Independent evidence review qualification; planned design only, no implementation claimed. -->

# Ownership

This file owns checking independent reviewer identity and approval compatibility.

# Does not own

This file does not own granting access or accepting a self-review override.

# Invariants

Original tester cannot approve their own evidence. Reviewer permissions must still be current for the exact revision.

# Integration

~~~text
Test authority evidence and requested reviewer decision
   ↓
Independent evidence review qualification
   ↓
Review gate
~~~

# Scalability

Resolve scoped tester/reviewer refs independently.

# Determinism

Pin revision, identity and observation time.

# Resource safety

Do not surface reviewer private details on denial.

# Errors

SameReviewer, EligibilityMissing and ScopeMismatch differ.

# Serialization

Store review roles and policy evidence by opaque ref.

# Testing

**Proposed; NotRun.** Original tester’s approval fails; eligible independent reviewer may sign the unchanged revision.
