<!-- Commodities shelf life reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the shelf life reference contract for Commodities `characteristics/commercial`. The planned target `src/characteristics/commercial/shelf_life_reference.rs` appears in the pinned master at source line 715.

# Does not own

This file does not own inventory, prices, trade, biological or chemical procedures, hazardous-use information, regulatory findings or Accounting recognition; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Store administrative descriptors, units and approved evidence references only. No formulations, production recipes, biological procedures or hazardous-use data. Equivalent units do not imply equivalent commodity grades. For shelf life reference, bound the characteristics / commercial record to its stable identifier, edition and explicit scope. Unknown and missing source data cannot become authoritative defaults.

# Integration

~~~text
non-sensitive approved merchandise descriptions and valid units
   ↓
Commodities shelf life reference contract
   ↓
qualified commodity comparison
~~~

# Scalability

No semantic limit is imposed on eligible shelf life reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnitUnknown`, `GradeNotEquivalent`, `DescriptorUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `descriptor_ref`, `grade_edition`, `unit_id`, `observation_ref`, `equivalence_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Two lots both weigh 25 kg but carry different approved grades. Keep exact quantity comparable without classing the goods as interchangeable. Verify the shelf life reference result tracks its own scoped evidence; an unavailable owner result stays unresolved.
