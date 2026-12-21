# Ownership

This file owns the security integration module surface contract for Analytics `security_integration`. Planned target `src/security_integration/mod.rs` appears in the [pinned master](../../ANALYTICS-DESIGN.md) at source line 3155.

Exact owning design pin: [rust/crates/domains/analytics/ANALYTICS-DESIGN.md:3155](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/analytics/ANALYTICS-DESIGN.md#L3155).

# Does not own

This file does not own authoritative data mutations, Accounting treatment, Ledger postings, payment or settlement, access grants, report issue state, or reusable mathematics owned by Common, Calculations, Statistics, Actuarial or Valuation.

# Invariants

Validate current authorization and permitted output before query, cache and export. Partition by scope and audience and prevent protected cohort disclosure under configured policy. Import does not grant access or qualify a source; approved disclosure is separate from delivery. Expose these mapped children: `analytical_resource_descriptor.rs`, `authorisation_reference.rs`, `benchmark_access.rs`, `cross_book_access.rs`, `dataset_access.rs`, `dimension_access.rs`, `drill_through_access.rs`, `export_access.rs`, `field_access.rs`, `metric_access.rs`, `security_context.rs`, `sensitive_operation.rs`. Module import does not execute work.

**File-specific invariant:** The security integration facade only exposes the exact owner-master children (security_context, analytical_resource_descriptor, dataset_access, metric_access, dimension_access, field_access, drill_through_access, benchmark_access, cross_book_access, export_access, sensitive_operation, authorisation_reference); supplying a child observation does not confer an authority or substitute independent evidence. Direct owner-local child contracts: `analytical_resource_descriptor.rs.md`, `authorisation_reference.rs.md`, `benchmark_access.rs.md`, `cross_book_access.rs.md`, `dataset_access.rs.md`, `dimension_access.rs.md`, `drill_through_access.rs.md`, `export_access.rs.md`, `field_access.rs.md`, `metric_access.rs.md`, `security_context.rs.md`, `sensitive_operation.rs.md`.

# Integration

```text
authorized dataset, licensed references and export recipients
   ↓
security integration module surface
   ↓
least-privilege exchange and review
```

Read only qualified evidence, retain original owner references, and return a result whose completeness and limitations can be checked by the consumer.

# Scalability

No semantic limit is imposed on eligible security integration module surface inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `AccessDenied`, `AudienceMismatch`, `DisclosureBlocked`, `SourceUnqualified`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `Scope`, `DecisionRef`, `AudienceRef`, `DatasetEdition`, `PolicyEdition`, `DisclosureMode`, `ReceiptRef`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

Apply [N](../../ANALYTICS-ACCEPTANCE-151.md#n) and the named invariant. Compare exact scoped values, independent evidence and completeness status; **NotRun** for this planned target.

**File-specific proposed acceptance (NotRun):** In an isolated security integration contract fixture, enumerate exactly 12 direct child contracts (security_context, analytical_resource_descriptor, dataset_access, metric_access, dimension_access, field_access, drill_through_access, benchmark_access, cross_book_access, export_access, sensitive_operation, authorisation_reference); omit the last declared child and require incomplete facade evidence, preserving the independently qualified first child.

Original acceptance trace: `rust/crates/domains/analytics/ANALYTICS-ACCEPTANCE-151.md#n`. This is design qualification only; execution and owner acceptance remain NotRun.
