<!-- Gross claim and ceded exposure; planned design only, no implementation claimed. -->

# Ownership

This file owns the link from gross claim to assessed ceded exposure.

# Does not own

This file does not own recognition, cash receipt or transfer.

# Invariants

Keep gross, assessed recoverable and actual confirmed receipt independently addressable.

# Integration

~~~text
Claim and treaty assessment
   ↓
Gross claim and ceded exposure
   ↓
Reinsurance reviewer
~~~

# Scalability

Index exposure by scoped treaty and claim.

# Determinism

Bind exact currency and treaty assessment version.

# Resource safety

Do not disclose linked claim evidence outside scope.

# Errors

MissingTreaty and UnmatchedReceipt differ.

# Serialization

Serialize separate exact gross, assessed and observed amounts.

# Testing

**Proposed; NotRun.** USD100 gross and USD30 assessed remains USD100 gross; no cash receipt follows.
