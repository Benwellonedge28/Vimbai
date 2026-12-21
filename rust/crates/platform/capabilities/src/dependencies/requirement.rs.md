# Ownership

This file owns the requirement contract for Capabilities `dependencies`. The planned target `src/dependencies/requirement.rs` appears in the [pinned master](../../CAPABILITIES-DESIGN.md) at pinned source line 1182.

# Does not own

This file does not own Book profiles, identity, access grants, billing, domain execution, financial effects or runtime deployment.

# Invariants

Reject unresolved or cyclic dependencies before marking available; activation grants no authorization. Unknown required versions cannot silently choose incompatible implementations. For requirement, pin the dependencies record, effective window and scope. Distinguish configuration, requested changes and verified owner outcomes.

Resolve required and optional prerequisites separately, distinguishing not-installed from unsupported editions.

# Integration

```text
approved provider inventory and available version evidence
   ↓
requirement
   ↓
admission and deployment review
```

Preserve original scoped source and exact evidence; published plan or descriptor, eligible, authorized, available, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible requirement work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DependencyCycle`, `VersionUnsupported`, `ActivationUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `version_range`, `provider_revision`, `dependency_graph`, `activation_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Capability needs exporter v2, installation has v1 plus approved optional renderer absent. Show required incompatible and optional unavailable distinctly, never ready.

Original acceptance context: Apply [C03](../../CAPABILITIES-ACCEPTANCE-168.md#c03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
