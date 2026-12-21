<!-- Absent applicability facts remain unqualified; planned design only, no implementation claimed. -->

# Ownership

This file owns typed missing applicability context and diagnostics.

# Does not own

This file does not own deciding legal applicability or approval to post.

# Invariants

Do not infer effective evidence from publication/adoption, and missing effective context is not proof of inapplicability. Distinguish invalid bounds from absent facts.

# Integration

~~~text
Supplied scoped facts and rule edition
   ↓
Absent applicability facts remain unqualified
   ↓
Applicability explanation view
~~~

# Scalability

Evaluate only actual required fields under budget.

# Determinism

Canonically order missing-field reason codes.

# Resource safety

Don't copy private values into diagnostic.

# Errors

EffectiveEvidenceMissing, InvalidBounds, UnsupportedProfile.

# Serialization

Rule edition, codes and separate disposition.

# Testing

**Proposed; NotRun.** Publication June and adoption July with effective evidence missing gives MissingContext, not Applicable.
