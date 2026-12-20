<!-- Capital programme completion evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns matching forecast and approved milestone records to independently accepted performance.

# Does not own

This file does not own handing over assets, creating payables or disposing property.

# Invariants

Approved milestone and accepted completion are distinct; evidence is qualified against the proper programme scope.

# Integration

~~~text
Milestones and owner completion evidence
   ↓
Capital programme completion evidence
   ↓
Capital oversight
~~~

# Scalability

Page milestone IDs in stable order.

# Determinism

Freeze approved and observed evidence editions separately.

# Resource safety

Do not mutate milestones or emit new obligations on review.

# Errors

MissingCompletion and WrongMilestone differ.

# Serialization

Keep expected, approved and qualified completion state separate.

# Testing

**Proposed; NotRun.** Three of four approved, only two with accepted evidence: qualify two completions and nothing else.
