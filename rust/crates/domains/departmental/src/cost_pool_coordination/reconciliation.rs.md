<!-- Verify total and method together; planned design only, no implementation claimed. -->

# Ownership

This file owns compare independently completed allocation and qualified driver.

# Does not own

This file does not own altering Costing results.

# Invariants

Both 60/30 and legacy 45/45 equal USD90; only certified 2:1 final outcome qualifies recommended driver.

# Integration

~~~text
Final Costing outcome and driver evidence
   ↓
Verify total and method together
   ↓
Departmental cost view
~~~

# Scalability

Read accepted part set under same run cut.

# Determinism

Compare exact allocation basis and totals.

# Resource safety

No method inference from matching USD total.

# Errors

MethodMismatch, CoverageIncomplete.

# Serialization

Preserve exact parts and role-specific decision.

# Testing

**Proposed; NotRun.** Equal-share output kept historically but flagged unqualified.
