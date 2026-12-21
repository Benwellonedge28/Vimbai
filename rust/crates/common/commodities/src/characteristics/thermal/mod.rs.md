# Ownership

This file owns the characteristics / thermal module surface contract for Commodities `characteristics/thermal`. The planned target `src/characteristics/thermal/mod.rs` appears in the [pinned master](../../../COMMODITIES-DESIGN.md) at source line 705.

# Does not own

This file does not own inventory, prices, trade, biological or chemical procedures, hazardous-use information, regulatory findings or Accounting recognition.

# Invariants

Store administrative descriptors, units and approved evidence references only. No formulations, production recipes, biological procedures or hazardous-use data. Equivalent units do not imply equivalent commodity grades. Expose only the applicable mapped interfaces: `boiling_point.rs`, `calorific_value.rs`, `melting_point.rs`, `temperature_condition.rs`. Importing a module does not adopt a rule or change canonical records.

Expose only administrative measurement reference types and their evidence status; no parameter inference or handling instruction.

# Integration

```text
non-sensitive approved merchandise descriptions and valid units
   ↓
characteristics / thermal module surface
   ↓
qualified commodity comparison
```

Preserve original scoped source and exact evidence; identified, sourced, mapped, approved, and independently qualified are distinct.

# Scalability

No semantic limit is imposed on eligible characteristics / thermal module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnitUnknown`, `GradeNotEquivalent`, `DescriptorUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `descriptor_ref`, `grade_edition`, `unit_id`, `observation_ref`, `equivalence_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A catalogue temperature-condition certificate reference is absent; the facade shows incomplete evidence rather than a default descriptor.

Apply [K02](../../../COMMODITIES-ACCEPTANCE-172.md#k02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
