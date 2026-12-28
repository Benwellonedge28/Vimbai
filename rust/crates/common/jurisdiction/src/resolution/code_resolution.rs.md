## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`resolve_code`: the place a code means on a day, as the register knew it. A list or edition the register does not hold is an error.

| Rule | Where it is tested |
| --- | --- |
| J1: the same code in two lists is ambiguous until the list is named, and the leading zero is kept | `the_same_code_in_two_lists_is_ambiguous_until_the_list_is_named` in `resolution/code_resolution.rs` |
| A code of a place that no longer exists is found only for its own days | `a_code_of_a_place_that_no_longer_exists_is_found_only_for_its_own_days` in `resolution/code_resolution.rs` |
| J3: a register as known before a change does not know it | `a_register_as_known_before_a_change_does_not_know_it` in `resolution/code_resolution.rs` |

<!-- Register-qualified territory codes; planned design only, no implementation claimed. -->

# Ownership

This file owns territory code lookup within a declared registry and edition.

# Does not own

This file does not own licensing or tax decisions.

# Invariants

Retain original spelling and keep matches across unqualified registers ambiguous

# Integration

~~~text
Code and pinned registers
   ↓
Register-qualified territory codes
   ↓
Jurisdiction reference readers
~~~

# Scalability

Index by registry and code; page matches

# Determinism

Use the pinned edition instead of import order

# Resource safety

Authorize registry scope before returning matches

# Errors

Ambiguous, NotFound and EditionUnavailable differ

# Serialization

Registry, edition and original text

# Testing

**Proposed; NotRun.** Two registries use 012; without scope the result is ambiguous, with A/S1 it preserves the leading zero.
