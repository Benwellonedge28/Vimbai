# Ownership

This file owns the Reference Data entry boundary for generic staged-dataset validation report descriptors and independently supplied semantic validator results. The [pinned owning design](../../REFERENCE-DATA-DESIGN.md) declares the module directory at line 402. Its functional boundary is grounded in lines 2165–2178, which declare DatasetValidator over StagedDataset returning ValidationReport or ReferenceError, with specialist validators supplied via approved composition rather than direct financial-domain imports. The module entry is a planned owner-local interface boundary; no additional child file names are asserted.

# Does not own

This file does not own specialist schema semantics, domain validation decisions, qualification authority, publication or activation. It preserves the independent owner result and existing related source contracts rather than replacing their functions.

# Invariants

A validation report refers to the exact staged dataset identity and schema edition and distinguishes structural versus semantic result. An absent or mismatched specialist result leaves semantic qualification unresolved; preserve independent validator references and do not duplicate the schema-owner or specialist validation algorithms.

# Integration

```text
Staged dataset descriptor and independently supplied specialist validation report
    ↓
validation module entry
    ↓
Reference qualification report reader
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

Version `dataset_ref, staged_edition, schema_ref, specialist_report_ref, structural_result, semantic_result, completeness` as descriptive records with explicit scope, report state and original source references. Do not serialize credentials or protected payloads.

# Testing

**Proposed acceptance (NotRun):** Toy staged dataset D2 has structural result Pass and independent specialist report S1 for D1 only. Report D2 structural Pass, semantic Unknown, retain S1 as historical evidence and leave active release D1 unchanged. No specialist call or publication.

Design prerequisite only; no runtime execution, owner acceptance or authority approval claimed.
