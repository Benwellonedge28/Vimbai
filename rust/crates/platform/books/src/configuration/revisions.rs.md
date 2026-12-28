# configuration/revisions.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The history of the money a Book kept. A Book may change its money at any time; the owner decided this on 2026-12-27, and that the original entries do not change.

Each change is a record (`BOOK_CURRENCY_CHANGE`) that is written once: the old money, the new money, what one of the old is worth in the new, the day, a reason, and the stamps of the last journal entries before it. Other settings have no history yet.

| Rule | Where it is tested |
| --- | --- |
| A figure in an earlier money is worth its amount times the rate of every change since. A record that names no money is in the first one | `a_figure_is_carried_through_every_change_since` |
| When a Book goes back to a money it kept before, what was recorded in that money counts one for one | `a_book_that_goes_back_shows_its_first_entries_as_they_were` |
| A change that cannot be read is an error, never a rate of one | `a_change_that_cannot_be_read_is_an_error` |

<!-- Versioned configuration history; planned design only, no implementation claimed. -->

# Ownership

This file owns versioned configuration history for a named Book cut.

# Does not own

This file does not own money movement, financial effects, entitlement authority or personal permissions.

# Invariants

Profile transition preserves predecessor and exact original history.

# Integration

~~~text
Scoped versioned configuration history evidence
   ↓
Versioned configuration history
   ↓
Book view restricted to versioned configuration history
~~~

# Scalability

Load only the required keyed versioned configuration history rows at the requested cutoff.

# Determinism

Pin scope and version for versioned configuration history and retain old Book revisions.

# Resource safety

Do not expose versioned configuration history rows from a foreign Book or act on missing evidence.

# Errors

MissingRevisionsEvidence, WrongBook.

# Serialization

Version versioned configuration history with Book ID, policy revision, evidence cut and typed unavailable state.

# Testing

**Proposed; NotRun.** Approved same-owner transition leaves prior Hustle edition reproducible.
