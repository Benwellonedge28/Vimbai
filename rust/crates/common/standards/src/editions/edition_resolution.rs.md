## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`edition_for`: the latest edition that applies to a period beginning on a day, among those issued by another day, and the later editions already issued that do not apply yet. None applying is an error.

| Rule | Where it is tested |
| --- | --- |
| An edition published in June, adopted in July and applying in August is not used in July (S02) | `an_edition_published_in_june_adopted_in_july_and_applying_in_august_is_not_used_in_july` in `registry/tests.rs` |
| The bundled register names the edition that applies to a year | `the_bundled_register_names_the_edition_that_applies_to_a_year` in `registry/tests.rs` |

<!-- Authority-qualified edition resolution; planned design only, no implementation claimed. -->

# Ownership

This file owns resolving exact publication edition under a declared publisher scope.

# Does not own

This file does not own legal advice or approving use.

# Invariants

Title-only query can remain ambiguous; never select a registry edition by provider arrival order.

# Integration

~~~text
Approved authority and publication evidence
   ↓
Authority-qualified edition resolution
   ↓
Citation lookup
~~~

# Scalability

Page candidate refs by publisher scope.

# Determinism

Freeze registry revision and exact requested edition.

# Resource safety

Respect authorized catalogue coverage.

# Errors

Ambiguous, NotFound and RegistryUnavailable differ.

# Serialization

Carry query scope and qualified edition refs.

# Testing

**Proposed; NotRun.** Same title across unrelated publishers yields ambiguity until publisher selected.
