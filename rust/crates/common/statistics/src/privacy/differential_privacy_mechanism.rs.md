# Ownership

This file owns the differential privacy mechanism contract for Statistics `privacy`. Planned Rust target `src/privacy/differential_privacy_mechanism.rs`. The pinned [Statistics design](../../STATISTICS-DESIGN.md) declares it at pinned source line 1472; this is not an implemented target.

# Does not own

This file does not own access to data, user-level decisions, actuarial/medical evaluation, financial recognition, postings, physical operations, cryptographic analysis or cryptographic randomness. Use only approved qualified statistical inputs and outputs.

# Invariants

Use established approved privacy library and governed privacy budget; not a bespoke mechanism or privacy bypass. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

Delegate approved aggregate protection only to an established privacy implementation under an explicit release policy and budget; never emit the raw result as fallback.

# Integration

```text
Authorized approved disclosure policy
   ↓
differential privacy mechanism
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

File-specific proposed acceptance (NotRun): Given a synthetic count report under a denied budget request, verify no released value and no raw total in the error. Before a permitted request reaches the backend, assert the query revision and authorized mechanism edition match.

Shared acceptance context: Apply [D146-H](../../STATISTICS-ACCEPTANCE-146.md#d146-h) (NotRun) at this module boundary. Compare older compatible output shape and current supported numerical scope separately. Compare outcome, coverage and original input references.
