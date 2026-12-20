<!-- Invoice numbering belongs to exact issuance edition; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped numbering guard and issuance replay.

# Does not own

This file does not own quotation approval, tax determination or numbering policy.

# Invariants

A quote never consumes an invoice number; import copy never originates number. Atomically bind original issue scope/edition/operation and return the same number from a matching retry. A changed edition requires a new owner decision.

# Integration

~~~text
Approved issue intent
   ↓
Invoice numbering belongs to exact issuance edition
   ↓
Issued document registry
~~~

# Scalability

Lookup original operation regardless of history size.

# Determinism

Pin issuer, Book, numbering edition and fiscal period.

# Resource safety

Unknown outcome resolves original before retry.

# Errors

NumberConflict, ChangedEdition, OutcomeUnknown.

# Serialization

Namespace, exact edition, operation and assigned number.

# Testing

**Proposed; NotRun.** Issue approved USD100 once; retry returns same number, quote stage consumed none.
