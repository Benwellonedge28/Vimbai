<!-- Src Models interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `model_capabilities.rs`, `model_compatibility.rs`, `model_constraints.rs`, `model_contract.rs`, `model_definition.rs`, `model_deprecation.rs`, `model_explanation.rs`, `model_lifecycle.rs`, `model_parameters.rs`, `model_reference.rs`, `model_registry.rs`, `model_selection.rs`, `model_validation.rs`, `model_versioning.rs`, `valuation_model.rs`. The pinned owner design declares `src/models/mod.rs` at line 501.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Valuation coordinates typed inputs and evidence; reusable numerical routines go to Calculations. Market-based, model-derived and indicative values must remain distinct. Expose only the mapped local interfaces: `model_capabilities.rs`, `model_compatibility.rs`, `model_constraints.rs`, `model_contract.rs`, `model_definition.rs`, `model_deprecation.rs`, `model_explanation.rs`, `model_lifecycle.rs`, `model_parameters.rs`, `model_reference.rs`, `model_registry.rs`, `model_selection.rs`, `model_validation.rs`, `model_versioning.rs`, `valuation_model.rs`. Importing the module makes no provider call and records no financial effect. Verify the declared composition of these previously qualified child contracts: `model_capabilities.rs`, `model_compatibility.rs`, `model_constraints.rs`, `model_contract.rs`, `model_definition.rs`, `model_deprecation.rs`, `model_explanation.rs`, `model_lifecycle.rs`, `model_parameters.rs`, `model_reference.rs`, `model_registry.rs`, `model_selection.rs`, `model_validation.rs`, `model_versioning.rs`, `valuation_model.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved method edition and verified or labelled market inputs
   ↓
Src Models interface composition
   ↓
pure calculation owner and reviewed results
~~~

# Scalability

No semantic limit is imposed on eligible models module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MethodUnsupported`, `CurveGap`, `UndefinedCalculation`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `method_edition`, `curve_snapshot`, `numeric_context`, `assumption_ref`, `output_unit`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A discount curve has no permitted tenor covering one cash flow. Report incomplete unless explicit approved interpolation is supported; do not fabricate a discount rate. For this module, compare closure over `model_capabilities.rs`, `model_compatibility.rs`, `model_constraints.rs`, `model_contract.rs`, `model_definition.rs`, `model_deprecation.rs`, `model_explanation.rs`, `model_lifecycle.rs`, `model_parameters.rs`, `model_reference.rs`, `model_registry.rs`, `model_selection.rs`, `model_validation.rs`, `model_versioning.rs`, `valuation_model.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
