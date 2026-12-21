<!-- Panel regression scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the panel regression contract for Statistics `econometrics`. The pinned owner design declares `src/econometrics/panel_regression.rs` at line 1191.

# Does not own

This file does not own claiming population representativeness, causal authority, clinical or investment advice, or downstream operational effects.

# Invariants

Use stable observation and group-time dimensions. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

# Integration

~~~text
Qualified economic time and panel data
   ↓
Panel regression scoped evidence
   ↓
Pure econometric fit results
~~~

# Scalability

No semantic limit is imposed on legitimate econometrics data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by registered hypothesis/design and stable eligible group or pair key. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Keep qualified scope and test assumptions separate; expose insufficient statistical evidence without approximate certainty.

# Errors

Use typed UnqualifiedDesign / InsufficientData / Unidentified / UnsupportedTest outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `model_ref`, `series_ref`, `basis`, `diagnostics`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

**Proposed; NotRun.** Two entities each provide two ordered periods with overlapping observation IDs in their own namespaces. Preserve the entity/period shape and reject a duplicate key within one entity/period, not across entities.
