# timezones/iana/transition_table.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

When a zone changed its clocks, worked out from its eras and rules in the order in which `zic`, the program of the database, does it.

| Rule | Where it is tested |
| --- | --- |
| Summer time, days that are left out, and days without midnight | `summer_time_begins_and_ends_when_the_rules_say`, `a_day_starts_at_midnight_unless_the_clocks_jump_over_it` in `timezones/timezone.rs` |

<!-- Versioned zone transition lookup; planned design only, no implementation claimed. -->

# Ownership

This file owns qualified exact offsets within declared transition coverage.

# Does not own

This file does not own choosing a fold/gap policy.

# Invariants

Uncovered instants do not borrow the most recent offset; folds retain qualified candidates.

# Integration

~~~text
Frozen transition data
   ↓
Versioned zone transition lookup
   ↓
Local-time conversion
~~~

# Scalability

Index transitions and page coverage.

# Determinism

Pin edition and exact instant.

# Resource safety

Reject unsorted or conflicting schedules.

# Errors

Uncovered, InvalidData and NoCandidate differ.

# Serialization

Keep zone, dataset edition, coverage and offsets.

# Testing

**Proposed; NotRun.** Synthetic fall 02:30 has two candidates; spring 02:30 has none.
