<!-- Nominal versus real valuation consistency; planned design only, no implementation claimed. -->

# Ownership

This file owns matching explicit nominal/real price basis on qualified cash flows and curve inputs.

# Does not own

This file does not own inflation forecasts, interpolation arithmetic or policy selection.

# Invariants

The basis must match before requesting a factor; a permissive tenor rule cannot cure a nominal/real mismatch.

# Integration

~~~text
Qualified flow and curve selection
   ↓
Nominal versus real valuation consistency
   ↓
Valuation discount context
~~~

# Scalability

Validate in bounded pages independent of portfolio cardinality.

# Determinism

Use pinned supplied inflation conversion evidence if provided; never substitute a current index.

# Resource safety

Preserve excluded operand evidence without qualifying an incomplete total.

# Errors

BasisMissing, BasisMismatch and TenorUncovered stay distinct.

# Serialization

Persist flow basis, rate basis, conversion reference and outcome reason.

# Testing

**Proposed; NotRun.** For a flow beyond qualified curve tenors report incomplete; for an in-range real flow with a nominal factor and no conversion report mismatch.
