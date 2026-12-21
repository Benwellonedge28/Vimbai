# Ownership

This file owns the differencing attack contract for Analytics `privacy`. Planned target `src/privacy/differencing_attack.rs` appears in the [pinned master](../../ANALYTICS-DESIGN.md) at source line 3191.

Exact owning design pin: [rust/crates/domains/analytics/ANALYTICS-DESIGN.md:3191](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/analytics/ANALYTICS-DESIGN.md#L3191).

# Does not own

This file does not own authoritative data mutations, Accounting treatment, Ledger postings, payment or settlement, access grants, report issue state, or reusable mathematics owned by Common, Calculations, Statistics, Actuarial or Valuation.

# Invariants

Validate current authorization and permitted output before query, cache and export. Partition by scope and audience and prevent protected cohort disclosure under configured policy. Import does not grant access or qualify a source; approved disclosure is separate from delivery. Keep differencing attack attached to the exact qualified privacy record. Preserve its declared source, time basis and whether it is observed, assumed, derived or unavailable.

**File-specific invariant:** Analytics must withhold any aggregate whose privacy qualification is unavailable and avoid revealing constituent or protected values in diagnostics; use independent owner privacy outcome, not procedures for reconstructing private values.

# Integration

```text
authorized dataset, licensed references and export recipients
   ↓
differencing attack
   ↓
least-privilege exchange and review
```

Read only qualified evidence, retain original owner references, and return a result whose completeness and limitations can be checked by the consumer.

# Scalability

No semantic limit is imposed on eligible differencing attack inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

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

**File-specific proposed acceptance (NotRun):** Toy aggregate report has incomplete privacy outcome. Return Withheld with no constituent values or reconstruction attempt; no actual personal data, NotRun.

Original acceptance trace: `rust/crates/domains/analytics/ANALYTICS-ACCEPTANCE-151.md#n`. This is design qualification only; execution and owner acceptance remain NotRun.
