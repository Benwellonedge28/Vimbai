## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user names a standard and edition on a report, and needs none of this; requirements, conformance and amendments wait for a standard whose requirements may be held, which waits on permission from its publisher.

<!-- Attributable amendment relationship; planned design only, no implementation claimed. -->

# Ownership

This file owns binding qualified amendment publication to its target clause or edition.

# Does not own

This file does not own activating amendment or determining local uptake.

# Invariants

Publication link itself does not establish future effective period or automatic local application.

# Integration

~~~text
Publisher provenance and scoped target reference
   ↓
Attributable amendment relationship
   ↓
Adoption and historical analysis
~~~

# Scalability

Page amendment tree by stable IDs.

# Determinism

Pin exact original and amendment editions.

# Resource safety

Do not copy protected text into relationship logs.

# Errors

UnknownTarget, RelationshipConflict and ScopeMismatch differ.

# Serialization

Serialize original/target refs and relation/evidence type.

# Testing

**Proposed; NotRun.** Known June amendment and July adoption do not qualify applicability before August.
