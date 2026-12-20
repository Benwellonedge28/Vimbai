<!-- Correlate qualified finding to exact observed cut; planned design only, no implementation claimed. -->

# Ownership

This file owns Correlate qualified finding to exact observed cut.

# Does not own

This file does not own Physical procedures, equipment actuation, operational authorization, or posting.

# Invariants

Verification in later epoch cannot rewrite earlier evidence

# Integration

~~~text
Independent qualified finding and original observation refs
   ↓
Correlate qualified finding to exact observed cut
   ↓
Audit reader
~~~

# Scalability

Index or page qualified verification by version at the fixed scoped cut

# Determinism

Use exact scoped IDs and stable proof editions for verification; replay itself creates no new effect

# Resource safety

Filter verification by current scope before exposing metadata; apply configured limits and Safe Rust

# Errors

Missing, stale or mismatched verification evidence cannot substantiate a qualified result

# Serialization

Typed Book and verification identity, owner ref, revision and explicit status

# Testing

**Proposed; NotRun.** Later valid finding attaches through successor link only
