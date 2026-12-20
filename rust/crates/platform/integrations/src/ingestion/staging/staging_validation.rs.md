<!-- Row-level import staging; planned design only, no implementation claimed. -->

# Ownership

This file owns separate staging disposition for every stable source row.

# Does not own

This file does not own financial recognition or journal writes.

# Invariants

Valid zero can stage; malformed or missing inputs never default to zero.

# Integration

~~~text
Parsed rows and scoped source edition
   ↓
Row-level import staging
   ↓
Import review
~~~

# Scalability

Validate bounded pages and resume by original row reference.

# Determinism

Pin schema, source and row ordering.

# Resource safety

Keep controlled diagnostics and raw values separately protected.

# Errors

MalformedValue, MissingRequired and UnsupportedEdition differ.

# Serialization

Store row identity, exact presence and disposition.

# Testing

**Proposed; NotRun.** Valid amount and explicit zero stage; malformed third row remains rejected and no row posts.
