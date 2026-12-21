<!-- Preserve receipt-before-invoice evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns Qualified estimated-obligation fact.

# Does not own

This file does not own Creating virtual invoice.

# Invariants

Correlate subsequent admitted bill to same underlying obligation before any accounting replacement.

# Integration

~~~text
Accepted accrual evidence
   ↓
Preserve receipt-before-invoice evidence
   ↓
Accounting
~~~

# Scalability

Index obligation refs.

# Determinism

Pin effective cut.

# Resource safety

No double recognized amount.

# Errors

SourceUnmatched.

# Serialization

Accrual and covered obligation IDs.

# Testing

**Proposed; NotRun.** USD100 accrual plus matched USD100 bill never shows USD200 from one obligation.
