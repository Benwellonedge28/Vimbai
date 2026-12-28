## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. What it would hold is `ClassificationCode::new` and `EditionBuilder::build`.

<!-- Code syntax and qualified edition checks; planned design only, no implementation claimed. -->

# Ownership

This file owns validating scope-specific lexical form and provenance before resolution.

# Does not own

This file does not own assigning new codes or selecting meanings.

# Invariants

Valid format does not qualify a code from a source whose edition is unverified. Preserve original spelling and evidence reference.

# Integration

~~~text
Candidate code, scheme edition and reviewed provenance
   ↓
Code syntax and qualified edition checks
   ↓
Classification resolver
~~~

# Scalability

Use bounded exact lookups for each code.

# Determinism

Pin grammar and registry edition.

# Resource safety

Reject unqualified input without exposing restricted registry details.

# Errors

InvalidSyntax, UnverifiedEdition and NoMatch are separate.

# Serialization

Store original code and distinct syntax/source outcomes.

# Testing

**Proposed; NotRun.** Unknown source edition and syntactically valid code 100 returns unqualified, not normalized accepted.
