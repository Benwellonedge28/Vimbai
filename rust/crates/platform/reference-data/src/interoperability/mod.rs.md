<!-- Src Interoperability module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named interoperability module interfaces, including `compatibility.rs`, `format_descriptor.rs`, `identifier_mapping.rs`, `import_contract.rs`, `package_exchange.rs`, `schema_mapping.rs`. The pinned owner design declares `src/interoperability/mod.rs` at line 1870.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Verify actual bytes with established integrity interfaces, completeness, scope and edition before activation. Partial transfer or stale offline metadata cannot prove current reference data. Expose the mapped local interfaces: `compatibility.rs`, `export_contract.rs`, `external_references.rs`, `format_descriptor.rs`, `identifier_mapping.rs`, `import_contract.rs`, `package_exchange.rs`, `schema_mapping.rs`, `verification.rs`. Importing the module performs no cache population, authoritative write or reference activation. Expose each previously verified child interface only in its declared role: `compatibility.rs`, `format_descriptor.rs`, `identifier_mapping.rs`, `import_contract.rs`, `package_exchange.rs`, `schema_mapping.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved package metadata and qualified destination scope
   ↓
Src Interoperability module boundary
   ↓
staged replica activation
~~~

# Scalability

No semantic limit is imposed on eligible interoperability module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PackageIncomplete`, `ScopeMismatch`, `VersionStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `package_id`, `content_ref`, `scope_ref`, `checkpoint`, `edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Lose final chunk of a dataset package: verification and activation stop; previous qualified edition remains and the downloader resumes the missing range only. In a synthetic composition fixture, import each previously qualified child (`compatibility.rs`, `format_descriptor.rs`, `identifier_mapping.rs`, `import_contract.rs`, `package_exchange.rs`, `schema_mapping.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
