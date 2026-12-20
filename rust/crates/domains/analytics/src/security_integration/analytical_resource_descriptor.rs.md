<!-- Analytical Resource Descriptor; planned design only, no implementation claimed. -->

# Ownership

This file owns the analytical resource descriptor contract for Analytics `security_integration`. Planned target `src/security_integration/analytical_resource_descriptor.rs` appears in the [pinned master](../../ANALYTICS-DESIGN.md) at source line 3157. The planned target `src/security_integration/analytical_resource_descriptor.rs` is declared in its pinned owner design, line 3157.

# Does not own

This file does not own authoritative data mutations, Accounting treatment, Ledger postings, payment or settlement, access grants, report issue state, or reusable mathematics owned by Common, Calculations, Statistics, Actuarial or Valuation.

# Invariants

Validate current authorization and permitted output before query, cache and export. Partition by scope and audience and prevent protected cohort disclosure under configured policy. Import does not grant access or qualify a source; approved disclosure is separate from delivery. Keep analytical resource descriptor attached to the exact qualified security integration record. Preserve its declared source, time basis and whether it is observed, assumed, derived or unavailable.

# Integration

~~~text
authorized dataset, licensed references and export recipients
   ↓
Analytical Resource Descriptor
   ↓
least-privilege exchange and review
~~~

# Scalability

No semantic limit is imposed on eligible analytical resource descriptor inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `AccessDenied`, `AudienceMismatch`, `DisclosureBlocked`, `SourceUnqualified`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `Scope`, `DecisionRef`, `AudienceRef`, `DatasetEdition`, `PolicyEdition`, `DisclosureMode`, `ReceiptRef`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** NotRun. A previously entitled reader loses access after a cached result was prepared. A reload and export return neutral denial; neither row existence nor counts leak. In the analytical resource descriptor projection, verify the scoped outcome specified in Invariants without assigning a new authoritative state.
