# Ownership

This file owns pure composition of independently supplied synthetic analytical result references. The precise master declaration is rust/crates/platform/intelligence/INTELLIGENCE-DESIGN.md:1390; planned source src/coordination/aggregation.rs. Documented logical interfaces: ResultRefs[], MetricRefs[], QualificationRefs[], GroupedResultRef, Coverage. This is a proposed owner-local design against merged main f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 and the composed design preview through Batch144; no active source exists at this path.

# Does not own

It does not own actual orchestration/scheduling, Runtime/Automation/Worker execution, external communication, permissions, sensitive data collection, domain financial semantics, canonical Common calculations or Ledger commitment. No actual operations are initiated by importing the planned module; hypothetical analysis only.

# Invariants

Only compatible units/scopes aggregate; conditional and partial results retain limitations; no new canonical financial arithmetic.

Supplied exact scope, version and qualification retained; unavailable inputs remain explicit. Advisory output not owner-authorized operation, proof of external result or financial effect.

# Integration

```text
supplied synthetic/public analytical descriptors and independently provided owner references
    ↓
src/coordination/aggregation.rs
    ↓
nonbinding analytical result or owner-local contract reader
```

Consumers retain originating references, result qualifications and explicit missing dependencies. The coordinator never substitutes for Application, Runtime, Worker or owner policies.

# Scalability

No semantic limit is imposed on the number of declared analytical work references and hypothetical model terms. Respect explicit caller budget, support bounded iteration and preserve partial coverage/unknown when interrupted. Do not claim a fixed implementation limit.

# Determinism

Identical supplied descriptors, versions, scope and reference order produce stable logical classifications. Canonically order only unordered sets; preserve predecessor relationships and semantically ordered inputs. No ambient state, wall-clock inference or automatic provider invocation.

# Resource safety

Future implementation Safe Rust, checked allocation, bounded reference validation, cancellation and resource release. No network access, private records, authority handling, job scheduling or persistent writes in this contract. Partial work remains partial.

# Errors

Distinguish malformed/missing descriptor, incompatible version or context, unsupported capability, cyclic dependency, absent qualification, contradiction and resource interruption. Preserve original request identity; never infer completion from receipt absence.

# Serialization

Version the logical fields (ResultRefs[], MetricRefs[], QualificationRefs[], GroupedResultRef, Coverage) with exact opaque references, source provenance and scope, coverage, qualifications and explicit absent/unknown distinction. No executable commands, private content or new domain arithmetic. Unknown mandatory semantics unsupported.

# Testing

Proposed synthetic case: Toy USD1 and EUR1 results cannot directly sum; two identical source refs not independent.

Check exact owner-child coverage where applicable (direct child count 0), version/scope mismatch, missing evidence, stable repeat input and interrupted result classification. Acceptance: NotRun; no feature execution.
