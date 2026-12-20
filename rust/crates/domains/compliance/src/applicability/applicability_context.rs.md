<!-- Effective control applicability context; planned design only, no implementation claimed. -->

# Ownership

This file owns binding framework edition, institution and effective cutoff before evaluation.

# Does not own

This file does not own creating grants or interpreting requirements as legal advice.

# Invariants

Matching control text in different frameworks does not imply coverage. Require an approved applicability basis tied to exact context.

# Integration

~~~text
Approved framework and contextual facts
   ↓
Effective control applicability context
   ↓
Applicability evaluator
~~~

# Scalability

Resolve each scoped framework with bounded reads.

# Determinism

Freeze policy and effective-date evidence.

# Resource safety

Only expose authority permitted for selected scope.

# Errors

UnknownFramework, NoApprovedBasis and OutsidePeriod differ.

# Serialization

Encode framework, edition, context and required decision reference.

# Testing

**Proposed; NotRun.** Two identical control texts across editions remain unresolved without applicability decisions.
