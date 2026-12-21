# Ownership

This file owns the planned biological descriptor catalogue module contract in the Commodities catalogue, for the exact implementation target `src/characteristics/biological/mod.rs`. The owner tree declares it at [rust/crates/common/commodities/COMMODITIES-DESIGN.md:699](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/commodities/COMMODITIES-DESIGN.md#L699); its descriptive schema or reference boundary is anchored at [line 1394](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/commodities/COMMODITIES-DESIGN.md#L1394). This is a new prerequisite design, not an existing implementation.

# Does not own

This file does not own material processing, synthesis, testing, measurement, diagnosis, hazard assessment, safety guidance, legal classifications or permission, inventory, financial valuation, data acquisition or source certification. It consumes qualified externally supplied catalogue descriptors only; no actual substance content, handling or biological procedures are defined here. Shared typed schema, exact numeric and unit semantics remain with their existing owners.

# Invariants

Expose only the four direct declared descriptive reference contracts. Distinguish species/variety references from supplied maturity/condition metadata; do not evaluate organisms or infer their state. Expose exactly these declared child contracts: `species_reference.rs.md`, `variety_reference.rs.md`, `maturity.rs.md`, `biological_condition.rs.md`. Keep original scoped source ID, definition revision, schema edition, applicability and evidence qualification separate. No default value, authority or certification arises from missing evidence; no data acquisition or action is triggered.

# Integration

```text
supplied scoped commodity catalogue descriptor references
   ↓
biological descriptor catalogue module contract (inert metadata)
   ↓
qualified owner-local commodity catalogue projection
```

Downstream consumers receive reference identity and explicit qualification/applicability state; presence is not confirmation of a claim or downstream authority.

# Scalability

No semantic limit is imposed on eligible scoped biological descriptor catalogue module records. Page stable catalogue IDs with externally configured memory and work budgets; a truncated batch must report incomplete rather than silently omit descriptors.

# Determinism

Freeze the supplied owner source, catalogue identity, definition revision and schema revision for a projection. Equal scoped references and revisions yield equal metadata views independent of input ordering; differently scoped equal labels stay distinct.

# Resource safety

Safe Rust only; bounded allocation and cooperative cancellation. Preserve previously qualified metadata on incomplete reads. No untrusted commands, live collection, hazardous-material or biological activity, or external action. Use only synthetic catalogue records during proposed tests.

# Errors

Distinguish unavailable reference, mismatched schema or namespace, unresolved qualification, and resource-budget exhaustion. Failures must not turn absent observations into concrete values or claim authority. Preserve prior qualified references and avoid leaking restricted content.

# Serialization

Version descriptor references with source namespace, source record ID, catalogue definition revision, schema edition, applicability status and qualification status. Missing, not applicable, claimed and externally qualified are distinct. Retain unrecognized version as unsupported rather than guessing its meaning; do not serialize raw source contents.

# Testing

**New prerequisite acceptance (NotRun):** Synthetic catalogue carries species and variety references but maturity and condition unavailable; manifest preserves four contract identities, reports two available and two unavailable and does not create observations.

Owner context: `rust/crates/common/commodities/COMMODITIES-ACCEPTANCE-172.md#k02` (existing owner-level case remains NotRun; it is not execution evidence for this prerequisite). Static verification checks exact owning tree, design headings, distinct fixture and dependency closure only. No implementation or feature acceptance has run.
