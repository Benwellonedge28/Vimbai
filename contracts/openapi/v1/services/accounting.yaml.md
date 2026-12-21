# Ownership

This file owns the handwritten service wire contract for Vimbai cash flow statement, version 1.0.0. Exact source [contracts/openapi/v1/services/accounting.yaml](accounting.yaml) at commit ad1ab92eba34d692aa4ab992876ee5d7a72c7b52, SHA-256 425b54792b3629456e9cd686713f05d5c6fc8590a01a10aafb89fc620582b1fe.
Owning design: [contracts/CONTRACTS-DESIGN.md](../../../CONTRACTS-DESIGN.md).

# Does not own

It does not own runtime routing, handler execution, authority, credential handling, domain calculations, ledger effects or deployment. The engine and authoritative owner interfaces retain these duties.

# Invariants

The pinned file has 3 path templates, 3 methods and 6 named component schemas. Anchor latestCashFlowStatement (GET /cash-flow-statement/latest/{company_id}); declared response keys: 200, 404. Handwritten service schema component ActivityLine, field description, required declarations description, amount, is_inflow. Preserve detailed wire shape independently of generated domain address inventory, not financial computation or commitment.

Pinned contract distinguishes latest (not found) from history (empty list with count zero), and requires exact internally derived statement totals; no update path. Do not reinterpret an empty period as a missing record.

# Integration

```text
Pinned owner service schemas
   ↓
OpenAPI accounting metadata contract
   ↓
Read-only route coverage and compatibility consumers
```

# Scalability

No semantic limit is imposed on scoped legitimate descriptor records. Process bounded pages within configured review budgets; return explicit incomplete evidence rather than silently dropping records.

# Determinism

Freeze OpenAPI edition, source digest, exact method/path/operationId tuples including latestCashFlowStatement (GET /cash-flow-statement/latest/{company_id}); compare reference targets and response keys deterministically, without merging labels across scopes.

# Resource safety

Use safe Rust owner tooling, checked sizes and bounded metadata inspection, only inert synthetic inputs. Never contact a listed address, operate a service, process live credentials or change business records. Preserve redacted diagnostic metadata.

# Errors

Report invalid YAML, missing operation label, unresolved local reference, compatibility change and incomplete coverage. Do not qualify unknown schemas or results.

# Serialization

Retain OpenAPI 3.1.0, info.version, actual method/path/operationId and declared parameters, response codes and component refs. Distinguish unspecified shape from verified response schema; no invented fields.

# Testing

**Proposed; NotRun.** Compare isolated schema metadata at latestCashFlowStatement (GET /cash-flow-statement/latest/{company_id}) and component ActivityLine; remove required declaration for description in a synthetic revision. Report drift requiring owner compatibility review, not unchanged schema. Synthetic snapshot with no statement: latest metadata is NotFound, history has count zero. A statement fixture with supplied inconsistent ending total must retain independently derived exact result, not caller total. No service invocation, deployment or financial effect.
