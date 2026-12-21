<!-- Public_Finance legacy appropriation contract contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the legacy appropriation contract contract for Public Finance `compatibility`. Planned target `src/compatibility/legacy_appropriation_contract.rs` appears in the pinned master at source line 3745. No Rust crate exists here at this pin.

# Does not own

This file does not own Budgeting consumption, Accounting recognition, Ledger posting, Treasury cash execution, legal determinations, access grants, or changes to source-owned records. It does not move money; no external dispatch, physical control, or financial effect.

# Invariants

Preserve original IDs, owner, fiscal year, currency and lifecycle state. Existing bounded or unknown-basis figures may be available as legacy, never as certified inputs. Stop activation on scope mismatch, ambiguous mapping or missing coverage. Legacy appropriation contract is denominated and bounded by its authoritative fiscal revision; qualify exact values and sign conventions without introducing a separate balance engine.

# Integration

~~~text
pinned legacy data and qualified original references
   ↓
Public_Finance legacy appropriation contract contract
   ↓
safe cutover and coverage checks
~~~

# Scalability

No semantic limit is imposed on eligible legacy appropriation contract inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `MigrationBlocked`, `LegacyScopeUnknown`, `CoverageGap`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `LegacyId`, `Scope`, `OriginalCurrency`, `OriginalPeriod`, `MappingEdition`, `BeforeSnapshot`, `AfterSnapshot`, `VerificationStatus`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** Two fiscal years carry USD 100 but one record is attached to the other year's fund. Equal total cannot qualify cutover; the old view stays available and unchanged. Separate negative fixture: keep the other pinned inputs and the numeric value equal, but substitute the evidence record for legacy appropriation contract from another Book or owner revision. The current legacy appropriation contract evidence must not qualify, even with equal values; neither record is rewritten.
