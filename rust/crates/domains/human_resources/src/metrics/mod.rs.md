# Ownership

This file owns workforce metric definition metadata and read-only aggregate report interpretation boundaries for prequalified, non-identifying summary records. The [pinned owning design](../../HUMAN-RESOURCES-DESIGN.md) declares the module directory at line 427. Its functional boundary is grounded in lines 2618–2641, which allocate general analytical algorithms to Analytics and define specific workforce measurement populations, evidence, interpretations, twelve metric definitions and undefined-ratio handling. The module entry is a planned owner-local interface boundary; no additional child file names are asserted.

# Does not own

This file does not own general statistical or analytical algorithms, individual monitoring or profiles, employee evaluation, personnel decisions, payroll, financial posting, or employee-level data access. It preserves the independent owner result and existing related source contracts rather than replacing their functions.

# Invariants

Every descriptive aggregate metric retains its measurement definition, population reference, denominator, period, exclusions and source. Undefined ratio is not observed zero. Distinguish headcount and FTE definition semantics rather than treating them as interchangeable; use independent prequalified aggregate evidence and present no individual records.

# Integration

```text
Prequalified synthetic aggregate workforce metric records and definition metadata
    ↓
metrics module entry
    ↓
Workforce aggregate report reader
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

Version `metric_definition_ref, population_ref, period, denominator_state, exclusions_ref, source_ref, aggregate_result_state` as descriptive records with explicit scope, report state and original source references. Do not serialize credentials or protected payloads.

# Testing

**Proposed acceptance (NotRun):** Toy aggregate training report T covers 0 applicable requirements and 0 completed; metric result Undefined, not zero. A separate toy report U covers 4 requirements and 0 completed and is independently qualified as zero. Preserve both source and period references, no individual records, ranking or personnel action.

Design prerequisite only; no runtime execution, owner acceptance or authority approval claimed.
