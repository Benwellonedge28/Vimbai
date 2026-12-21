# Ownership

This file owns the Reference Data entry boundary for scoped aggregate compatibility report references, including release edition compatibility and typed reported outcomes. The [pinned owning design](../../REFERENCE-DATA-DESIGN.md) declares the module directory at line 423. Its functional boundary is grounded in lines 1139–1157 (immutable snapshot of exact compatible dataset releases) and 1196–1199 (typed incompatible result and no silent default), with specialist schema/resolution/verification contracts named at lines 628–637, 1176 and 2283. The module entry is a planned owner-local interface boundary; no additional child file names are asserted.

# Does not own

This file does not own Common semantic conversion, schema evolution, resolution decisions, verification algorithm, publishing or activating a dataset. It preserves the independent owner result and existing related source contracts rather than replacing their functions.

# Invariants

Compatibility report metadata distinguishes source and target dataset releases, snapshot identity, applicable schema reference and independently reported outcome. A missing report cannot substitute a new release into an immutable snapshot. Existing schema, resolution and verification contracts remain authoritative for their particular findings; this entry merely preserves the combined descriptor boundaries.

# Integration

```text
Pinned dataset snapshot metadata and owner compatibility report references
    ↓
compatibility module entry
    ↓
Reference Data catalogue and snapshot reader
```

Importing the module performs no operation or change to an authoritative record.

# Scalability

No semantic limit is imposed on eligible scoped report records. Process bounded pages with explicit completeness and source edition rather than collapsing incomplete pages into a complete result.

# Determinism

For identical scoped references and immutable evidence editions, produce identical descriptive outcome and reason. Never use display labels or arrival order as authoritative identity.

# Resource safety

Safe Rust only; preserve source references within configured memory and work budgets. Cancellation is a typed incomplete read. No protected contents or service calls are needed for the module's descriptor inventory.

# Errors

Keep invalid, unsupported, incomplete and explicitly qualified evidence distinct. Failure to qualify an independent report remains unresolved; preserve known prior outcomes rather than creating a replacement result.

# Serialization

Version `source_release_ref, candidate_release_ref, snapshot_ref, schema_ref, report_ref, reported_outcome` as descriptive records with explicit scope, report state and original source references. Do not serialize credentials or protected payloads.

# Testing

**Proposed acceptance (NotRun):** Toy snapshot S pins release A; candidate B has identical label but owner report states Incompatible for A-to-B. Report the incompatibility on the exact pair and retain S pinned to A. No new snapshot activation, schema conversion, or financial mutation.

Design prerequisite only; no runtime execution, owner acceptance or authority approval claimed.
