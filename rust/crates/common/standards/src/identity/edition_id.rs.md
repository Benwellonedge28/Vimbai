## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`EditionId`, written `standard@label`. The label is the publisher's own, kept as written.

<!-- Qualified edition identity; planned design only, no implementation claimed. -->

# Ownership

This file owns stable edition identity scoped to publisher and publication.

# Does not own

This file does not own selecting legal authority or judging applicability.

# Invariants

An edition label is not globally unique. Require publisher binding before treating two labels as same edition.

# Integration

~~~text
Publisher registry and registered edition
   ↓
Qualified edition identity
   ↓
Reference resolver
~~~

# Scalability

Index scoped identities without fixed edition count.

# Determinism

Pin authority and exact identity convention.

# Resource safety

Do not expose unpublished records through alternate lookups.

# Errors

UnknownEdition and AmbiguousIdentity differ.

# Serialization

Store authority, publication and edition IDs with typed revision.

# Testing

**Proposed; NotRun.** Two publishers sharing a display title remain distinguishable without first-match resolution.
