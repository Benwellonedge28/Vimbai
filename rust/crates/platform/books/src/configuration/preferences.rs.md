<!-- Persistent Book preferences; planned design only, no implementation claimed. -->

# Ownership

This file owns persistent book preferences for a named Book cut.

# Does not own

This file does not own money movement, financial effects, entitlement authority or personal permissions.

# Invariants

Save under stable Book key and not generic profile label.

# Integration

~~~text
Scoped persistent book preferences evidence
   ↓
Persistent Book preferences
   ↓
Book view restricted to persistent book preferences
~~~

# Scalability

Load only the required keyed persistent book preferences rows at the requested cutoff.

# Determinism

Pin scope and version for persistent book preferences and retain old Book revisions.

# Resource safety

Do not expose persistent book preferences rows from a foreign Book or act on missing evidence.

# Errors

MissingPreferencesEvidence, WrongBook.

# Serialization

Version persistent book preferences with Book ID, policy revision, evidence cut and typed unavailable state.

# Testing

**Proposed; NotRun.** Two Household Books retain independent home-page order.

## As built, 2027-01-02

Built in `preferences.rs`. Tested by `two_books_of_one_type_keep_their_own_preferences`.
