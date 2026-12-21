<!-- Independent economic effect qualification; planned design only, no implementation claimed. -->

# Ownership

This file owns checking that a claimed effect type has matching evidence from its owner.

# Does not own

This file does not own performing business event, financial posting or approving payment.

# Invariants

Economic events may contain accepted movement evidence without proving financial results. Transport or invoice amount evidence cannot change effect tag.

# Integration

~~~text
Scoped observation and asserted effect references
   ↓
Independent economic effect qualification
   ↓
Qualification filter
~~~

# Scalability

Check evidence per asserted effect without broad details.

# Determinism

Pin effect owner, original identity and scope.

# Resource safety

Do not retry an unresolved external mutation.

# Errors

OwnerEvidenceMissing, EffectKindMismatch and ScopeDenied differ.

# Serialization

Record effect class, exact scope and independently proven status.

# Testing

**Proposed; NotRun.** USD2.50 times nine accepted supports a draft amount but no posted journal or paid claim.
