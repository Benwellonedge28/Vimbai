# Ownership

This file owns the REST interpretation catalogue facade for resource, operation, endpoint-label, pagination, error and version descriptors. Exact planned target `rust/crates/platform/integrations/src/protocols/rest/mod.rs` appears in the [pinned master](../../../INTEGRATIONS-DESIGN.md) at line 825 ([immutable owner pin](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md#L825)). Design-only; no runtime migration.

# Does not own

This file does not own physical transport, provider calls, external dispatch, live credentials, authority decisions, business mutation, financial meaning or ledger posting. It owns read-side interpretation of inert synthetic records only.

# Invariants

Represent a resource descriptor, declared operation, endpoint label, page evidence and error independently under the declared format edition. An incomplete page set cannot appear complete; an operation label cannot authorize or perform a request. Existing misplaced operation and error companions are exactly relocated to this owner without duplication.

Exact local child design contracts: [resource_descriptor.rs](resource_descriptor.rs.md), [operation_mapping.rs](operation_mapping.rs.md), [endpoint_mapping.rs](endpoint_mapping.rs.md), [pagination_binding.rs](pagination_binding.rs.md), [error_mapping.rs](error_mapping.rs.md), [version_binding.rs](version_binding.rs.md). No other local imports are implied.

# Integration

```text
Frozen external-format observation descriptor
   ↓
protocols / rest / mod metadata contract
   ↓
Read-only integration catalogue and reconciliation consumer
```

# Scalability

No semantic limit is imposed on scoped historical observations; bound each review batch by configured resources, return explicit incomplete status with a continuation reference. Do not conflate missing observations with an empty complete result.

# Determinism

Pin resource identity, declared revision, original observation references and page coverage evidence; preserve explicit order and unknown gaps. No ambient timestamps or remote lookups qualify a historical record.

# Resource safety

Use safe Rust, checked lengths and immutable scoped source references; retain only necessary descriptor metadata within configured review budgets. No network, dispatch, credential processing or model mutation.

# Errors

VersionMismatch, UnknownResource, CoverageUnknown, MappingUnqualified, BudgetExceeded. Report unresolved, conflict and invalid records distinctly; preserve source references, not silent substitutes.

# Serialization

Version resource label, representation edition, operation reference, opaque endpoint label, page-evidence reference and reported error kind. Preserve absent, invalid and explicit zero distinctly; retain original identifiers and source edition without claiming owner outcome.

# Testing

**NotRun.** Local synthetic acceptance: Synthetic R1/V1 has page P1 and declared continuation P2 absent; R1/V2 has a complete separate page set. Preserve V1 incomplete and V2 distinct; a recorded operation label proves neither request execution nor domain effect. Also retain the scoped evidence separation in [I02](../../../INTEGRATIONS-ACCEPTANCE-169.md#i02); neither this companion nor the existing suite is evidence of implemented behavior.
