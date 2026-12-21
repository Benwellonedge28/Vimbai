# Ownership

This file owns the handwritten service wire contract for Vimbai equity changes, version 1.0.0. Exact source [contracts/openapi/v1/services/equity.yaml](equity.yaml) at commit ad1ab92eba34d692aa4ab992876ee5d7a72c7b52, SHA-256 54cc9db5dc2d15dc4a0d05e839c915cb991b74627b2e1dd35db7d00ca76823f5.
Owning design: [contracts/CONTRACTS-DESIGN.md](../../../CONTRACTS-DESIGN.md).

# Does not own

It does not own runtime routing, handler execution, authority, credential handling, domain calculations, ledger effects or deployment. The engine and authoritative owner interfaces retain these duties.

# Invariants

The pinned file has 4 path templates, 4 methods and 8 named component schemas. Anchor listEquityTransactions (GET /equity-changes/transactions/{company_id}); declared response keys: 200, 400. Handwritten service schema component TransactionRequest, field company_id, required declarations company_id, transaction_type. Preserve detailed wire shape independently of generated domain address inventory, not financial computation or commitment.

Pinned compatibility derives amount from shares and price when the provided amount is zero; preserve that legacy behavior explicitly, distinguish it from true reported zero in proposed canonical data. Query filter label tx_type remains separate from record field transaction_type.

# Integration

```text
Pinned owner service schemas
   ↓
OpenAPI equity metadata contract
   ↓
Read-only route coverage and compatibility consumers
```

# Scalability

No semantic limit is imposed on scoped legitimate descriptor records. Process bounded pages within configured review budgets; return explicit incomplete evidence rather than silently dropping records.

# Determinism

Freeze OpenAPI edition, source digest, exact method/path/operationId tuples including listEquityTransactions (GET /equity-changes/transactions/{company_id}); compare reference targets and response keys deterministically, without merging labels across scopes.

# Resource safety

Use safe Rust owner tooling, checked sizes and bounded metadata inspection, only inert synthetic inputs. Never contact a listed address, operate a service, process live credentials or change business records. Preserve redacted diagnostic metadata.

# Errors

Report invalid YAML, missing operation label, unresolved local reference, compatibility change and incomplete coverage. Do not qualify unknown schemas or results.

# Serialization

Retain OpenAPI 3.1.0, info.version, actual method/path/operationId and declared parameters, response codes and component refs. Distinguish unspecified shape from verified response schema; no invented fields.

# Testing

**Proposed; NotRun.** Compare isolated schema metadata at listEquityTransactions (GET /equity-changes/transactions/{company_id}) and component TransactionRequest; remove required declaration for company_id in a synthetic revision. Report drift requiring owner compatibility review, not unchanged schema. Synthetic old record carries explicit zero plus shares and price under the legacy derive convention; flag it as derived, not verified zero. An unchanged tx_type filter must not be silently renamed. No service invocation, deployment or financial effect.
