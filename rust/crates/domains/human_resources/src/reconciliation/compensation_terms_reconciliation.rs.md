<!-- Historical gross and linked delta; planned design only, no implementation claimed. -->

# Ownership

This file owns compare exact original terms and independently approved adjustment request.

# Does not own

This file does not own reposting or applying pay.

# Invariants

USD240 original separate from USD20 requested adjustment for +2h; no pay evidence from terms.

# Integration

~~~text
Original terms snapshot and linked late approval
   ↓
Historical gross and linked delta
   ↓
Payroll evidence review
~~~

# Scalability

Page original and correction child scopes.

# Determinism

Pin terms/cut per edition.

# Resource safety

Missing exact original rate blocks reconciliation.

# Errors

TermsBasisUnknown.

# Serialization

Keep original and correction amounts as distinct roles.

# Testing

**Proposed; NotRun.** Reconcile +2 only and no change to original gross or settlement.
