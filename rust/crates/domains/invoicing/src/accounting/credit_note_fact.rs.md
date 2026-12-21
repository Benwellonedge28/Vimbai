<!-- Keep approved credit source immutable; planned design only, no implementation claimed. -->

# Ownership

This file owns Typed credit correction fact.

# Does not own

This file does not own Editing original invoice.

# Invariants

Require owning issued note and exact original line.

# Integration

~~~text
Issued credit note
   ↓
Keep approved credit source immutable
   ↓
Accounting
~~~

# Scalability

Index note refs.

# Determinism

Pin revision and Money.

# Resource safety

No missing authority fallback.

# Errors

NoteUnapproved.

# Serialization

Original invoice and note refs.

# Testing

**Proposed; NotRun.** Approved USD10 correction preserves original USD100 bytes.
