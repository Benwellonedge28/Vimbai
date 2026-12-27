# schedules/schedule_occurrence.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. It is part of `schedules/schedule_generator.rs` or of the definition it reads.

<!-- Schedule occurrence identity distinct from display date; planned design only, no implementation claimed. -->

# Ownership

This file owns binding a nominal occurrence and its adjusted projection.

# Does not own

This file does not own choosing holiday policy or completing a scheduled operation.

# Invariants

Distinct nominal dates remain separate occurrences even when adjusted dates match. Paged and full expansions use same stable order.

# Integration

~~~text
Approved recurrence and exact adjustment policy
   ↓
Schedule occurrence identity distinct from display date
   ↓
Schedule reader
~~~

# Scalability

Page with immutable deterministic continuation.

# Determinism

Pin series, nominal date and recurrence edition.

# Resource safety

Do not issue application actions from projection.

# Errors

OrdinalConflict and CoverageMissing differ.

# Serialization

Store nominal date, adjusted date, ordinal and policy ref.

# Testing

**Proposed; NotRun.** Two nominal dates adjusting to same day produce two IDs even across page boundary.
