<!-- Control observation sample coverage; planned design only, no implementation claimed. -->

# Ownership

This file owns qualified sample membership, eligible population and observed operations count.

# Does not own

This file does not own setting control tolerance or certifying effectiveness.

# Invariants

Zero sampled operations cannot qualify a successful operating-effectiveness disposition, even with an approved control design.

# Integration

~~~text
Frozen candidate population and reviewed sample
   ↓
Control observation sample coverage
   ↓
Control testing
~~~

# Scalability

Stream sample refs and maintain exact counters.

# Determinism

Freeze eligible population and sampling rule.

# Resource safety

Do not include protected operation payloads in reports.

# Errors

SampleNotRun, EmptyPopulation and MissingEvidence differ.

# Serialization

Store population, sample and qualified denominator evidence separately.

# Testing

**Proposed; NotRun.** Approved design with zero sampled operations reports NotRun for operating effect.
