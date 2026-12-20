<!-- Exit confirmation does not prove follow-through; planned design only, no implementation claimed. -->

# Ownership

This file owns record confirmed effective end with exact employment evidence.

# Does not own

This file does not own granting access clearance or issuing settlement.

# Invariants

Actual exit confirmation requires separate access and settlement receipts to qualify their own states.

# Integration

~~~text
Qualified exit proof and optional downstream receipts
   ↓
Exit confirmation does not prove follow-through
   ↓
Separation case summary
~~~

# Scalability

Page independent outstanding scopes.

# Determinism

Pin expected exit version and qualified time.

# Resource safety

No automatic payroll/privilege mutation.

# Errors

DownstreamReceiptUnknown.

# Serialization

Retain employment end and each proof separately.

# Testing

**Proposed; NotRun.** Confirm exit without downstream proofs; no cleared/settled status.
