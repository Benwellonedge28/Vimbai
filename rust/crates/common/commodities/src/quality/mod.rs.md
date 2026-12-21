# Ownership

This file owns the quality module surface contract for Commodities `quality`. The planned target `src/quality/mod.rs` appears in the [pinned master](../../COMMODITIES-DESIGN.md) at source line 748.

# Does not own

This file does not own inventory, prices, trade, biological or chemical procedures, hazardous-use information, regulatory findings or Accounting recognition.

# Invariants

Store administrative descriptors, units and approved evidence references only. No formulations, production recipes, biological procedures or hazardous-use data. Equivalent units do not imply equivalent commodity grades. Expose only the applicable mapped interfaces: `conformity_result.rs`, `contamination_reference.rs`, `defect_reference.rs`, `dry_matter.rs`, `foreign_matter.rs`, `laboratory_reference.rs`, `moisture_content.rs`, `quality_attribute.rs`, `quality_evaluation.rs`, `quality_evidence.rs`, `quality_observation.rs`, `quality_profile.rs`, `quality_requirement.rs`, `quality_status.rs`, `sampling_reference.rs`. Importing a module does not adopt a rule or change canonical records.

Keep source observation and accepted quality classification distinct under the exact specimen record identity, without treatment recommendations.

# Integration

```text
non-sensitive approved merchandise descriptions and valid units
   ↓
quality module surface
   ↓
qualified commodity comparison
```

Preserve original scoped source and exact evidence; identified, sourced, mapped, approved, and independently qualified are distinct.

# Scalability

No semantic limit is imposed on eligible quality module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnitUnknown`, `GradeNotEquivalent`, `DescriptorUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `descriptor_ref`, `grade_edition`, `unit_id`, `observation_ref`, `equivalence_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A quality label is supplied with no accepted assessment evidence; report source label and separate unresolved qualification.

Apply [K02](../../COMMODITIES-ACCEPTANCE-172.md#k02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
