<!-- Comparable earned-value cut and undefined ratios; planned design only, no implementation claimed. -->

# Ownership

This file owns earned-value operands and qualified comparison.

# Does not own

This file does not own posting costs or choosing Accounting policy.

# Invariants

Pin approved baseline and exact scope, cut and currency for PV/EV/AC. Actual cost must come from owner. Distinguish absent cost from measured zero or mathematically undefined ratio; keep original exact operands and round only under declared display policy.

# Integration

~~~text
Approved cut and qualified value/cost
   ↓
Comparable earned-value cut and undefined ratios
   ↓
Performance report
~~~

# Scalability

Page at common cut retaining uncovered items.

# Determinism

Same operands and method reproduce result.

# Resource safety

Reject wrong units before arithmetic.

# Errors

CostNotQualified, CutMismatch, DenominatorZero.

# Serialization

Baseline, cutoff, operand provenance, Money and ratio disposition.

# Testing

**Proposed; NotRun.** PV100 EV80 AC90 yields SV−20 CV−10 SPI0.8 CPI8/9; zero PV and absent AC remain distinct.
