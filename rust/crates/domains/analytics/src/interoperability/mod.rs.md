<!-- Src Interoperability module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named interoperability module interfaces, including `currency_mapping.rs`, `dimension_mapping.rs`, `export_contract.rs`, `import_contract.rs`, `metric_mapping.rs`, `schema_reference.rs`, `unit_mapping.rs`. The pinned owner design declares `src/interoperability/mod.rs` at line 3289.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Validate current authorization and permitted output before query, cache and export. Partition by scope and audience and prevent protected cohort disclosure under configured policy. Import does not grant access or qualify a source; approved disclosure is separate from delivery. Expose these mapped children: `currency_mapping.rs`, `dimension_mapping.rs`, `export_contract.rs`, `exports/`, `import_contract.rs`, `imports/`, `metric_mapping.rs`, `schema_reference.rs`, `unit_mapping.rs`. Module import does not execute work. Expose each previously verified child interface only in its declared role: `currency_mapping.rs`, `dimension_mapping.rs`, `export_contract.rs`, `import_contract.rs`, `metric_mapping.rs`, `schema_reference.rs`, `unit_mapping.rs`. Importing the group dispatches no work.

# Integration

~~~text
authorized dataset, licensed references and export recipients
   ↓
Src Interoperability module boundary
   ↓
least-privilege exchange and review
~~~

# Scalability

No semantic limit is imposed on eligible interoperability module surface inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `AccessDenied`, `AudienceMismatch`, `DisclosureBlocked`, `SourceUnqualified`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `Scope`, `DecisionRef`, `AudienceRef`, `DatasetEdition`, `PolicyEdition`, `DisclosureMode`, `ReceiptRef`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** NotRun. A previously entitled reader loses access after a cached result was prepared. A reload and export return neutral denial; neither row existence nor counts leak. In a synthetic composition fixture, import each previously qualified child (`currency_mapping.rs`, `dimension_mapping.rs`, `export_contract.rs`, `import_contract.rs`, `metric_mapping.rs`, `schema_reference.rs`, `unit_mapping.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
