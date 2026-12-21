# Ownership

This file owns the handwritten service wire contract for Vimbai job costing, version 1.0.0. Exact source [contracts/openapi/v1/services/job-costing.yaml](job-costing.yaml) at commit ad1ab92eba34d692aa4ab992876ee5d7a72c7b52, SHA-256 55e73e2b1c9135ada0af6336838b70d005e3d3409bb2226b49705806b96099bd.
Owning design: [contracts/CONTRACTS-DESIGN.md](../../../CONTRACTS-DESIGN.md).

# Does not own

It does not own runtime routing, handler execution, authority, credential handling, domain calculations, ledger effects or deployment. The engine and authoritative owner interfaces retain these duties.

# Invariants

The pinned file has 4 path templates, 4 methods and 9 named component schemas. Anchor listJobs (GET /job-costing/jobs/{company_id}); declared response keys: 200, 400. Handwritten service schema component JobRequest, field company_id, required declarations company_id, contract_value. Preserve detailed wire shape independently of generated domain address inventory, not financial computation or commitment.

Pinned service contract couples recorded cost and running total in one logical owner outcome; confirmation requires independent evidence. Gross_margin and avg_margin are JSON numeric ratios while contract_value, total_cost, gross_profit and amount are exact decimal strings.

# Integration

```text
Pinned owner service schemas
   ↓
OpenAPI job-costing metadata contract
   ↓
Read-only route coverage and compatibility consumers
```

# Scalability

No semantic limit is imposed on scoped legitimate descriptor records. Process bounded pages within configured review budgets; return explicit incomplete evidence rather than silently dropping records.

# Determinism

Freeze OpenAPI edition, source digest, exact method/path/operationId tuples including listJobs (GET /job-costing/jobs/{company_id}); compare reference targets and response keys deterministically, without merging labels across scopes.

# Resource safety

Use safe Rust owner tooling, checked sizes and bounded metadata inspection, only inert synthetic inputs. Never contact a listed address, operate a service, process live credentials or change business records. Preserve redacted diagnostic metadata.

# Errors

Report invalid YAML, missing operation label, unresolved local reference, compatibility change and incomplete coverage. Do not qualify unknown schemas or results.

# Serialization

Retain OpenAPI 3.1.0, info.version, actual method/path/operationId and declared parameters, response codes and component refs. Distinguish unspecified shape from verified response schema; no invented fields.

# Testing

**Proposed; NotRun.** Compare isolated schema metadata at listJobs (GET /job-costing/jobs/{company_id}) and component JobRequest; remove required declaration for company_id in a synthetic revision. Report drift requiring owner compatibility review, not unchanged schema. Synthetic cost observation missing corresponding owner total evidence remains unresolved. A margin ratio is allowed as JSON number, but an equal numeric amount encoded as JSON number is incompatible with the pinned money shape. No service invocation, deployment or financial effect.
