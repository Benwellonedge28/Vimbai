<!-- Book descriptor identity; planned design only, no implementation claimed. -->

# Ownership

This file owns book descriptor identity for a named Book cut.

# Does not own

This file does not own money movement, financial effects, entitlement authority or personal permissions.

# Invariants

Canonical Book identity is not profile name or account label.

# Integration

~~~text
Scoped book descriptor identity evidence
   ↓
Book descriptor identity
   ↓
Book view restricted to book descriptor identity
~~~

# Scalability

Load only the required keyed book descriptor identity rows at the requested cutoff.

# Determinism

Pin scope and version for book descriptor identity and retain old Book revisions.

# Resource safety

Do not expose book descriptor identity rows from a foreign Book or act on missing evidence.

# Errors

MissingDescriptorEvidence, WrongBook.

# Serialization

Version book descriptor identity with Book ID, policy revision, evidence cut and typed unavailable state.

# Testing

**Proposed; NotRun.** Same owner can hold separate Hustle and Sole Trader Books.

## As built, 2027-01-02

Built in `descriptor.rs`. Tested by `two_books_with_one_name_are_two_books_and_a_renamed_book_is_the_same_one`.
