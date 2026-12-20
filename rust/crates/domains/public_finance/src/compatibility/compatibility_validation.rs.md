<!-- Public_Finance compatibility validation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the compatibility validation contract for Public Finance `compatibility`. Planned target `src/compatibility/compatibility_validation.rs` appears in the pinned master at source line 3752. No Rust crate exists here at this pin.

# Does not own

This file does not own Budgeting consumption, Accounting recognition, Ledger posting, Treasury cash execution, legal determinations, access grants, or changes to source-owned records. It does not move money; no external dispatch, physical control, or financial effect.

# Invariants

Preserve original IDs, owner, fiscal year, currency and lifecycle state. Existing bounded or unknown-basis figures may be available as legacy, never as certified inputs. Stop activation on scope mismatch, ambiguous mapping or missing coverage. For compatibility validation, return evidence and typed validity before promotion; missing links, ambiguous revisions and stale authority cannot become complete results.

# Integration

~~~text
pinned legacy data and qualified original references
   ↓
Public_Finance compatibility validation contract
   ↓
safe cutover and coverage checks
~~~

# Scalability

No semantic limit is imposed on eligible compatibility validation inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `MigrationBlocked`, `LegacyScopeUnknown`, `CoverageGap`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `LegacyId`, `Scope`, `OriginalCurrency`, `OriginalPeriod`, `MappingEdition`, `BeforeSnapshot`, `AfterSnapshot`, `VerificationStatus`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** Two fiscal years carry USD 100 but one record is attached to the other year's fund. Equal total cannot qualify cutover; the old view stays available and unchanged. Separate synthetic fixture: Keep the numeric values equal but substitute the scoped compatibility validation evidence from another Book or owner revision. The result remains unqualified; neither source record is rewritten.
