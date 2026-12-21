<!-- Valuation tax basis compatibility; planned design only, no implementation claimed. -->

# Ownership

This file owns checking declared before- or after-tax assumptions across the candidate scenario.

# Does not own

This file does not own determining tax rules, actual tax liability or posting journals.

# Invariants

Projected scenario values carry their basis and are estimates. The module must not derive missing tax adjustments or report matched totals as recorded obligations.

# Integration

~~~text
Scenario inputs and owner-qualified adjustments
   ↓
Valuation tax basis compatibility
   ↓
Value estimate qualification
~~~

# Scalability

Validate assumptions by flow scenario, with independent scoped diagnostics.

# Determinism

Pin input adjustment editions; same numbers with different tax basis are distinct evidence.

# Resource safety

Do not expose confidential tax detail in general-purpose diagnostics.

# Errors

MissingTaxBasis and InconsistentTaxBasis are distinct from a qualified estimate.

# Serialization

Persist basis and references to approved adjustment evidence; serialize estimate status explicitly.

# Testing

**Proposed; NotRun.** Qualify USD80 downside versus USD100 base as estimates with compatible basis; reject mixing pre-tax flows with post-tax rate without approved adjustment.
