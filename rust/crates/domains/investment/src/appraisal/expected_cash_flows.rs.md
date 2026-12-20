<!-- Appraisal preserves scenario cash-flow vintage; planned design only, no implementation claimed. -->

# Ownership

This file owns basis and provenance of expected cash flow rows.

# Does not own

This file does not own actual cash observation, selecting source rate, or approving financing.

# Invariants

Pin scenario, period, sign, currency, initial contribution and approved forecast edition. A future forecast revision cannot replace earlier appraisal inputs. Unknown stream elements remain unresolved rather than defaulting to zero; independent owner receipts distinguish realized flows from expectations.

# Integration

~~~text
Versioned proposal cash flows and assumptions
   ↓
Appraisal preserves scenario cash-flow vintage
   ↓
Investment appraisal
~~~

# Scalability

Page expected flows using declared horizon and known required components.

# Determinism

Hold identical basis for repeated appraisal; new forecast creates new scenario revision.

# Resource safety

No live action or qualified currency interchange without matching basis.

# Errors

ProjectionBasisMismatch, ExpectedFlowMissing, ScenarioUnqualified.

# Serialization

Scenario and forecast editions, exact signed Money/period, source and expected/observed category.

# Testing

**Proposed; NotRun.** Old forecast about year two remains unchanged after update; missing year-one fee prevents covered comparison, not a zero fee.
