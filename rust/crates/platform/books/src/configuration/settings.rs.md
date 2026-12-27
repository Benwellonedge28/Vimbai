# configuration/settings.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Which currency a Book keeps, and how many decimal places a currency has. Every domain asks here, so none of them guesses.

| Rule | Where it is tested |
| --- | --- |
| The Book's currency is in its settings. A Book that never said keeps US dollars; one that cannot be read is an error | `a_book_that_never_said_keeps_dollars` |
| Decimal places come from the register `vimbai_currency`, then, for money of the Book's own, from its currencies. An unknown currency is refused | `a_books_own_money_has_its_own_places_and_an_unknown_one_is_refused` |
| A known currency that a Book holds with wrong places, as an earlier fault left them, still has its right ones | same test |
| An amount with a part the currency does not have is refused, with every digit shown | `a_part_nobody_can_pay_is_refused_with_every_digit` |

Exchange rates and conversion belong to banking, and the register to `crates/common/currency`. The other settings of a Book are not here yet.

<!-- Owner-scoped configuration reads; planned design only, no implementation claimed. -->

# Ownership

This file owns owner-scoped configuration reads for a named Book cut.

# Does not own

This file does not own money movement, financial effects, entitlement authority or personal permissions.

# Invariants

Do not infer or mutate financial semantics.

# Integration

~~~text
Scoped owner-scoped configuration reads evidence
   ↓
Owner-scoped configuration reads
   ↓
Book view restricted to owner-scoped configuration reads
~~~

# Scalability

Load only the required keyed owner-scoped configuration reads rows at the requested cutoff.

# Determinism

Pin scope and version for owner-scoped configuration reads and retain old Book revisions.

# Resource safety

Do not expose owner-scoped configuration reads rows from a foreign Book or act on missing evidence.

# Errors

MissingSettingsEvidence, WrongBook.

# Serialization

Version owner-scoped configuration reads with Book ID, policy revision, evidence cut and typed unavailable state.

# Testing

**Proposed; NotRun.** Read a Company's date display preference without modifying journal dates.
