# Ownership

This file owns the planned opaque regulatory category reference contract in the Commodities catalogue, for the exact implementation target `src/regulatory/hazardous_material_reference.rs`. The owner tree declares it at [rust/crates/common/commodities/COMMODITIES-DESIGN.md:892](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/commodities/COMMODITIES-DESIGN.md#L892); its descriptive schema or reference boundary is anchored at [line 1709](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/commodities/COMMODITIES-DESIGN.md#L1709). This is a new prerequisite design, not an existing implementation.

# Does not own

This file does not own material processing, synthesis, testing, measurement, diagnosis, hazard assessment, safety guidance, legal classifications or permission, inventory, financial valuation, data acquisition or source certification. It consumes qualified externally supplied catalogue descriptors only; no actual substance content, handling or biological procedures are defined here. Shared typed schema, exact numeric and unit semantics remain with their existing owners.

# Invariants

The reference is supplied externally and retains jurisdiction, edition and qualification status; no reference confers permission to purchase, handle, transport, import or export anything. Keep original scoped source ID, definition revision, schema edition, applicability and evidence qualification separate. No default value, authority or certification arises from missing evidence; no data acquisition or action is triggered.

# Integration

```text
supplied scoped commodity catalogue descriptor references
   ↓
opaque regulatory category reference contract (inert metadata)
   ↓
qualified owner-local commodity catalogue projection
```

Downstream consumers receive reference identity and explicit qualification/applicability state; presence is not confirmation of a claim or downstream authority.

# Scalability

No semantic limit is imposed on eligible scoped opaque regulatory category reference records. Page stable catalogue IDs with externally configured memory and work budgets; a truncated batch must report incomplete rather than silently omit descriptors.

# Determinism

Freeze the supplied owner source, catalogue identity, definition revision and schema revision for a projection. Equal scoped references and revisions yield equal metadata views independent of input ordering; differently scoped equal labels stay distinct.

# Resource safety

Safe Rust only; bounded allocation and cooperative cancellation. Preserve previously qualified metadata on incomplete reads. No untrusted commands, live collection, hazardous-material or biological activity, or external action. Use only synthetic catalogue records during proposed tests.

# Errors

Distinguish unavailable reference, mismatched schema or namespace, unresolved qualification, and resource-budget exhaustion. Failures must not turn absent observations into concrete values or claim authority. Preserve prior qualified references and avoid leaking restricted content.

# Serialization

Version descriptor references with source namespace, source record ID, catalogue definition revision, schema edition, applicability status and qualification status. Missing, not applicable, claimed and externally qualified are distinct. Retain unrecognized version as unsupported rather than guessing its meaning; do not serialize raw source contents.

# Testing

**New prerequisite acceptance (NotRun):** Toy category reference H1 with source jurisdiction J-A and edition 2 is supplied but qualification missing; H2 uses J-B and same label. Preserve separate opaque references without classification inference or authorization.

Owner context: `rust/crates/common/commodities/COMMODITIES-ACCEPTANCE-172.md#k03` (existing owner-level case remains NotRun; it is not execution evidence for this prerequisite). Static verification checks exact owning tree, design headings, distinct fixture and dependency closure only. No implementation or feature acceptance has run.
