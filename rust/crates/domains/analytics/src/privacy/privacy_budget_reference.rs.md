<!-- Analytics privacy budget reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the privacy budget reference contract for Analytics `privacy`. Planned target `src/privacy/privacy_budget_reference.rs` appears in the pinned master at source line 3192.

# Does not own

This file does not own authoritative data mutations, Accounting treatment, Ledger postings, payment or settlement, access grants, report issue state, or reusable mathematics owned by Common, Calculations, Statistics, Actuarial or Valuation; no actions or permissions are applied by this read model; no external dispatch, physical control, or financial effect.

# Invariants

Validate current authorization and permitted output before query, cache and export. Partition by scope and audience and prevent protected cohort disclosure under configured policy. Import does not grant access or qualify a source; approved disclosure is separate from delivery. Bind the privacy budget reference to the qualified owner and exact immutable revision. It can explain a result but cannot promote an unknown source, grant access or perform a business effect.

# Integration

~~~text
authorized dataset, licensed references and export recipients
   ↓
Analytics privacy budget reference contract
   ↓
least-privilege exchange and review
~~~

# Scalability

No semantic limit is imposed on eligible privacy budget reference inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `AccessDenied`, `AudienceMismatch`, `DisclosureBlocked`, `SourceUnqualified`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `Scope`, `DecisionRef`, `AudienceRef`, `DatasetEdition`, `PolicyEdition`, `DisclosureMode`, `ReceiptRef`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** A previously entitled reader loses access after a cached result was prepared. A reload and export return neutral denial; neither row existence nor counts leak. Verify the privacy budget reference result tracks its own scoped evidence; an unavailable owner result stays unresolved.
