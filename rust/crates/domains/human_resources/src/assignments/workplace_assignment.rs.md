<!-- Dated workplace assignment scope; planned design only, no implementation claimed. -->

# Ownership

This file owns retain old/new workplace affiliation by qualified identity.

# Does not own

This file does not own moving unrelated records or granting access.

# Invariants

Reassignment replaces current view only forward; prior workplace still reconstructible.

# Integration

~~~text
Approved scoped worksite transfer and worker ID
   ↓
Dated workplace assignment scope
   ↓
HR timeline
~~~

# Scalability

Index independent worksite/date refs.

# Determinism

Pin effective boundaries and owner proof.

# Resource safety

No alias collision across Books.

# Errors

WorkplaceScopeMismatch.

# Serialization

Preserve original and successor interval receipts.

# Testing

**Proposed; NotRun.** Same name in other Book never shares workplace update.
