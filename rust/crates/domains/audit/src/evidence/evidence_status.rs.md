<!-- Typed evidence readiness state; planned design only, no implementation claimed. -->

# Ownership

This file owns classifying received/verified/incomplete/protected audit evidence records.

# Does not own

This file does not own certifying assertion effectiveness or treating collected counts as completeness.

# Invariants

Collection, integrity and required coverage are separate fields. An inaccessible reference stays unqualified for this view.

# Integration

~~~text
Evidence receipt, coverage basis and current scope
   ↓
Typed evidence readiness state
   ↓
Audit workpapers view
~~~

# Scalability

Fold typed states against manifest pages.

# Determinism

Freeze evidence versions and visible scope cutoff.

# Resource safety

Suppress unavailable protected details even when a prior index exists.

# Errors

IntegrityUnknown, CoverageIncomplete and Withheld differ.

# Serialization

Store qualified evidence class, status and minimal scoped refs.

# Testing

**Proposed; NotRun.** Eight received and valid out of ten expected cannot qualify complete evidence.
