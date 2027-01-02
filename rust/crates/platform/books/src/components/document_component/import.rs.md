<!-- Components / import; planned design only, no implementation claimed. -->

# Ownership

This file owns the import contract for Books `components/document_component`. The planned target `src/components/document_component/import.rs` appears in the [pinned master](../../../BOOKS-DESIGN.md) at source line 1400.

# Does not own

This file does not own organisation authority, identity, role grants, ledger posting, Accounting rules, pricing or replication transport. No protected action is initiated by this companion.

# Invariants

Use approved library interfaces for package integrity and confidentiality; never design new primitives. Verify actual package bytes and scope before reference activation; transport metadata is not verified content. For import, bind the components / document component record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states. This boundary only supplies internal administrative metadata or evidence; recovery does not confer current authority or enable sync, posting, or writer promotion.

# Integration

~~~text
authorized versioned Book package and approved library interfaces
   ↓
Components / import
   ↓
verified package reader and selected importer
~~~

# Scalability

No semantic limit is imposed on eligible import work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ContainerUnsupported`, `ScopeMismatch`, `PackageUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `container_edition`, `book_id`, `manifest_revision`, `scope_ref`, `compatibility_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise a qualifying fixture and one counterexample at this boundary: For import, bind the components / document component record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states. The latter must retain prior qualified state and cannot grant authority.

## As built, 2027-01-02

Built in `import.rs`. Tested by `a_changed_document_is_refused`.
