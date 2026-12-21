<!-- Credit note is an immutable linked issuance; planned design only, no implementation claimed. -->

# Ownership

This file owns qualified issue of approved correction against exact original.

# Does not own

This file does not own refund, posting or rewriting original invoice.

# Invariants

Approved correction is independently numbered against preserved original edition. Drafts never imply adjustments; retry yields same issue. Changed amount/edition requires fresh approval.

# Integration

~~~text
Approved correction and original issue
   ↓
Credit note is an immutable linked issuance
   ↓
Invoicing register and Accounting input
~~~

# Scalability

Page immutable history by original edition.

# Determinism

Pin reason, edition and intent.

# Resource safety

Preserve originals, don't post or refund.

# Errors

DraftUnapproved, CorrectionConflict, IssueUnknown.

# Serialization

Original/correction IDs and exact amount, issue outcome.

# Testing

**Proposed; NotRun.** USD10 credit to USD100 original keeps original bytes intact and issues one correction.
