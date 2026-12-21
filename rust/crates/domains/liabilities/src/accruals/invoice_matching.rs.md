<!-- Invoice match consumes one unbilled obligation; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped accrued, unbilled and invoiced classification.

# Does not own

This file does not own supplier authorization, accounting recognition or posting.

# Invariants

Verify supplier and exact service obligation of both sources. Move only eligible invoiced portion in the qualified projection; original accrual evidence remains. Competing invoices cannot consume the same unbilled share.

# Integration

~~~text
Qualified accrual and supplier invoice
   ↓
Invoice match consumes one unbilled obligation
   ↓
Liability view and accounting correction review
~~~

# Scalability

Page valid links with fixed cutoff and coverage.

# Determinism

Pin original invoice line, accrual revision and exact currency.

# Resource safety

Guard consumption without changing original journal.

# Errors

AccrualLinkMismatch, InputScopeMismatch, OverlapAlreadyApplied.

# Serialization

Accrual and invoice-line IDs, unbilled and invoiced amounts with receipts.

# Testing

**Proposed; NotRun.** Accrued USD100 and qualified invoiced USD80 gives 20 unbilled +80 invoiced, not USD180.
