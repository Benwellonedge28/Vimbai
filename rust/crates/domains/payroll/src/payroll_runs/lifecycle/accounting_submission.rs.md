> **Do not create this Rust file.** `payroll_commitment.rs` in the application layer does this. Reason and full list: [the folder page](../mod.rs.md). The rest of this page is kept as
> design history.

<!-- Accounting submission and posting distinction; planned design only, no implementation claimed. -->

# Ownership

This file owns handoff approved payroll scope and retain original owner status.

# Does not own

This file does not own posting ledgers or issuing payment.

# Invariants

HR appointment is not a payroll run; accounting submission is not durable Ledger posting.

# Integration

~~~text
Approved payroll exact run revision and independent accounting receipt
   ↓
Accounting submission and posting distinction
   ↓
Accounting integration
~~~

# Scalability

Batch scoped work with stable intent keys.

# Determinism

Pin original run and owner operation identity.

# Resource safety

Unknown receipts never allow repeat effects.

# Errors

UnqualifiedRun and PostingUnknown.

# Serialization

Keep submission, interpretation and durable posting separate.

# Testing

**Proposed; NotRun.** Offer or appointment doesn't submit; a draft accounting reply doesn't mark posted.
