## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`CodeQuery` and `CodeLookup`: a code in a named edition gives its category, or says plainly that the edition holds no such code.

<!-- Scheme-scoped classification lookup; planned design only, no implementation claimed. -->

# Ownership

This file owns exact code identity under one scheme and edition.

# Does not own

This file does not own Accounting account selection or scheme publication.

# Invariants

Repeated code does not imply concept equivalence across schemes. Require exact qualified edition and preserve authorized candidates for ambiguity without guessing.

# Integration

~~~text
Scoped code and qualified registry
   ↓
Scheme-scoped classification lookup
   ↓
Catalogue and semantic owners
~~~

# Scalability

Index by scheme and bounded candidate cursor.

# Determinism

Pin edition and order independence.

# Resource safety

Only authorized scope, no shadow fallback.

# Errors

Ambiguous, NotFound, EditionEvidenceMissing.

# Serialization

Scheme and revision, original code and concept ID.

# Testing

**Proposed; NotRun.** Code 100 in schemes A/B stays distinct; unscoped lookup returns ambiguity.
