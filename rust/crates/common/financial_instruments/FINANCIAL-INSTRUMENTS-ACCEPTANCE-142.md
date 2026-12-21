# Ownership

This file owns acceptance for 507 planned Financial Instruments targets at `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`. None of the proposed runtime cases below have run.

# Does not own

This file does not own investing, ownership, custody, trading, legal approval, regulatory certification, independently governed domain or financial outcomes.

# Invariants

At the pin, [Equity share classes](../../domains/equity/src/share_classes.rs) documents the legacy voting vocabulary and classes without company identity. [Treasury debt management](../../domains/treasury/src/debt_management.rs) has existing monthly schedule behavior. Preserve those boundaries and require independently qualified issuer and contract mapping for new definitions. Financial Instruments remains design-only.

# Integration

```text
Pinned source facts and scope-controlled fixtures
   ↓
Financial Instruments independent acceptance
   ↓
implementation and verification gates
```

Sequence: qualified issue/issuer definitions and exact terms; independent evidence and scoped taxonomy; compatibility, registry activation and regression. No phase takes over financial or operational ownership.

# Scalability

No semantic limit is imposed on legitimate record counts or quantities. Measure page sizes and workload throughput separately from business semantics.

# Determinism

Use pinned registered editions, both temporal cutoffs, qualified owner inputs and exact contractual arithmetic. Measure full identity and reference parity, not totals.

# Resource safety

Use isolated fixtures, safe Rust and approved data. Do not simulate passing production gates from baseline results.

# Errors

Distinguish NotRun, Blocked, Failed and Passed; documentation validation is not runtime readiness.

# Serialization

Fixtures retain scope, stable IDs, exact units/currency, precision, evidence and qualified independent outcomes.

# Testing

## Handoff qualification

D142-A: reused ticker and same-named classes retain exact issue, issuer, venue and historical cutoff.

Pinned owner: `rust/crates/common/financial_instruments/FINANCIAL-INSTRUMENTS.md`. This suite does not assert that a crate is active at this path. Use only isolated synthetic fixtures. The original named cases are preserved and remain **NotRun**. Static checks do not qualify implementation.

## D142-A

**Issuer, class and independent venue identity (NotRun).** Two authorized issuers use the same class label, and a venue reuses ticker X in a later effective interval. Keep exact issue/issuer/class/venue and historical cutoff distinct. Preserve existing Equity class behavior, including its limited vocabulary and Book-scoped classes without company field; any new qualified issuer mapping must reject ambiguity rather than guess.

## D142-B

**Exact terms without financial effects (NotRun).** A floating-rate issue has exact USD1,000 face amount, authorized index+edition, quarterly reset and explicit day-count basis. With index evidence unavailable, leave rate observation unavailable, not fixed or zero. A contracted USD30 coupon is due/eligible only under approved terms, not paid or posted. A separate notional figure must not substitute face principal or custody.

## D142-C

**Instrument families are reference-only (NotRun).** For a convertible with qualified USD100 face amount and reviewed conversion ratio of two target units per eligible component, model the dated right and linked target. No applied conversion, target holding, payment or Ledger receipt arises from a definition. A tokenized representation references qualified legal instrument identity but never stores keys or builds transactions.

## D142-D

**Corporate actions and bitemporal discovery (NotRun).** An approved 2-for-1 split is announced but not applied. Keep approved terms and original instrument edition visible; no register quantity changes. After an independently confirmed versioned action, preserve the historical cutoff and retain separate effective status. Identical display symbols from different scopes remain discoverable as separate candidates.

## D142-E

**Qualified reference vs syntax and legacy (NotRun).** A correctly shaped identifier with approved valid check digit but no qualifying registry assignment is structurally valid only. Replacing expected currency or class reference without changing visual values is unqualified. Import a legacy monthly loan as documented scope/terms; new nonmonthly profile requires actual qualified terms and does not alter old API behavior.

## D142-F

**Scoped overlay and atomic registry activation (NotRun).** A scoped Book overlay supplies a display alias but cannot override verified issuer, maturity or broad permissions. Stage snapshot with same row count but wrong underlying mapping; reject activation. Re-run with approved complete mapping and simulated lost reply; original activation resolves once, old readers retain pinned snapshot.

## D142-G

**Validation and reproducible benchmarking (NotRun).** Freeze approved fixture versions and compare indexed queries and historical scopes with reference outcome before measuring. Exercise overflow, variant incompatibility, ambiguous lookup and unknown maturity without substituting values. Run concurrent readers across approved edition switch; no reader mixes source vintages.
