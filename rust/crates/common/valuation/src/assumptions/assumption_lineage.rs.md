<!-- As-of lineage of valuation assumptions; planned design only, no implementation claimed. -->

# Ownership

This file owns preserving original source adoption and correction refs under effective and recorded cutoffs.

# Does not own

This file does not own updating old valuation results or source market data.

# Invariants

Late corrections require new attributable analysis; never change older qualified replay inputs.

# Integration

~~~text
Original assumption set and corrected source observations
   ↓
As-of lineage of valuation assumptions
   ↓
Historical valuation replay
~~~

# Scalability

Traverse scope-bound version chain with checkpoints.

# Determinism

Pin both time axes and predecessor refs.

# Resource safety

Withhold unrelated market or asset facts.

# Errors

OriginalRevisionMissing and CorrectedInputOutsideCut differ.

# Serialization

Store original assumption version, source cut and successor refs.

# Testing

**Proposed; NotRun.** Corrected quote received after cutoff leaves prior result unchanged and creates a new linked result only on revaluation.
