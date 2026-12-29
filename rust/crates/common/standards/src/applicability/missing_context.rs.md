## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user names a standard and edition on a report, and needs none of this; requirements, conformance and amendments wait for a standard whose requirements may be held, which waits on permission from its publisher.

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
