## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. What it would hold is `ClassificationScheme` in `schemes/scheme.rs`.

<!-- Jurisdiction-specific scheme scope; planned design only, no implementation claimed. -->

# Ownership

This file owns binding classification aliases to approved scoped scheme context.

# Does not own

This file does not own determining statutory duties or choosing default geographic scheme.

# Invariants

Jurisdiction qualification must be deliberate and does not make identically formatted codes interchangeable.

# Integration

~~~text
Authority-qualified jurisdiction and scheme descriptor
   ↓
Jurisdiction-specific scheme scope
   ↓
Regional classification resolution
~~~

# Scalability

Page only exact scoped scheme candidates.

# Determinism

Pin jurisdiction and registry editions.

# Resource safety

Do not disclose other tenant overlays through ambiguity diagnostics.

# Errors

AmbiguousScope and MissingJurisdiction differ.

# Serialization

Encode scheme and qualified jurisdiction scope separately.

# Testing

**Proposed; NotRun.** Code 100 in distinct regional schemes requires explicit selection.
