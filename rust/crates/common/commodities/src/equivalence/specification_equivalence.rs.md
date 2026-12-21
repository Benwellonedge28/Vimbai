<!-- Commodities specification equivalence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the specification equivalence contract for Commodities `equivalence`. The planned target `src/equivalence/specification_equivalence.rs` appears in the pinned master at source line 833.

# Does not own

This file does not own inventory, prices, trade, biological or chemical procedures, hazardous-use information, regulatory findings or Accounting recognition; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Store administrative descriptors, units and approved evidence references only. No formulations, production recipes, biological procedures or hazardous-use data. Equivalent units do not imply equivalent commodity grades. For specification equivalence, preserve source and target identities and mapping edition. Exact, approximate, partial, ambiguous and unmapped results remain distinguishable.

# Integration

~~~text
non-sensitive approved merchandise descriptions and valid units
   ↓
Commodities specification equivalence contract
   ↓
qualified commodity comparison
~~~

# Scalability

No semantic limit is imposed on eligible specification equivalence work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnitUnknown`, `GradeNotEquivalent`, `DescriptorUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `descriptor_ref`, `grade_edition`, `unit_id`, `observation_ref`, `equivalence_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Two lots both weigh 25 kg but carry different approved grades. Keep exact quantity comparable without classing the goods as interchangeable. Verify the specification equivalence result tracks its own scoped evidence; an unavailable owner result stays unresolved.
