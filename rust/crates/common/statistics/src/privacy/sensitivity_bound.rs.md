# Ownership

This file owns the sensitivity bound contract for Statistics `privacy`. Planned Rust target `src/privacy/sensitivity_bound.rs`. The pinned [Statistics design](../../STATISTICS-DESIGN.md) declares it at pinned source line 1471; this is not an implemented target.

# Does not own

This file does not own access to data, user-level decisions, actuarial/medical evaluation, financial recognition, postings, physical operations, cryptographic analysis or cryptographic randomness. Use only approved qualified statistical inputs and outputs.

# Invariants

Use qualified analyst supplied bound and verify compatible input shape. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

Consume a reviewed versioned contribution and sensitivity declaration for the exact approved business aggregate query; stale or missing evidence blocks release qualification.

# Integration

```text
Authorized approved disclosure policy
   ↓
sensitivity bound
   ↓
Protected aggregate statistics outputs
```

Use explicit numeric and qualifier ports. Calculated summaries or fitted outputs do not constitute approved source data, causal proof or business action.

# Scalability

No semantic limit is imposed on legitimate privacy data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by approved schema/model, scoped immutable dataset provenance and stable concern key. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Validate in isolated scoped fixtures and preserve old wire behavior; disclose only authorized aggregated values.

# Errors

Use typed SchemaUnsupported / ScopeDenied / MappingConflict / NotRun outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `purpose`, `scope`, `budget_ref`, `sensitivity_ref`, `decision`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

File-specific proposed acceptance (NotRun): Given approved synthetic report bound B for query revision 2, reuse it against a different query revision 3 with identical output dimensions; reject the binding instead of treating the declaration as universally valid.

Shared acceptance context: Apply [D146-H](../../STATISTICS-ACCEPTANCE-146.md#d146-h) (NotRun) at this module boundary. Compare older compatible output shape and current supported numerical scope separately. Compare outcome, coverage and original input references.
