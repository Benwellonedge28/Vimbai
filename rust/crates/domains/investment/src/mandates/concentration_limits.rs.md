<!-- Concentration evidence uses full matching exposure basis; planned design only, no implementation claimed. -->

# Ownership

This file owns scope-qualified comparison of measured issuer exposure and approved threshold.

# Does not own

This file does not own placing trades, trade approval, or owning market values.

# Invariants

Require fully covered comparable numerator/denominator using same cutoff, approved FX basis and scoped governing mandate. Separate measured breach from hypothetical rebalance and from an incomplete denominator. Nested issuer relationships require qualified mapping, not text equality.

# Integration

~~~text
Qualified position exposure and mandate revision
   ↓
Concentration evidence uses full matching exposure basis
   ↓
Investment review and Risk evidence
~~~

# Scalability

Page issuer/currency baskets at one cut without omitting unresolved holdings.

# Determinism

Freeze look-through basis, cut, exact amounts and approved threshold.

# Resource safety

No instructions to execute trades; blocked coverage means unresolved.

# Errors

DenominatorIncomplete, IssuerMappingUnknown, ThresholdUnverified.

# Serialization

Exposure set, numerator/denominator, threshold and measured versus hypothetical state.

# Testing

**Proposed; NotRun.** Fully covered USD35 of USD100 exceeds 30%; missing part of denominator cannot certify a breach by the same percentage.
