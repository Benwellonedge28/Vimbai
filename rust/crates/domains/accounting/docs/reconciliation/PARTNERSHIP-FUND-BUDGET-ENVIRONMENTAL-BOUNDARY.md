# Partnership Fund Budget Environmental Boundary

Baseline: `2d52888d0b9532e0b9586e251aad44dc9bfca575`. Design-only evidence: first 2400 characters of each domain design. Proposed reconciliation; full contracts and executable conformance pending. No Common or Calculations Rust source read.

## Partnerships

Evidence: `rust/crates/domains/partnerships/PARTNERSHIPS-DESIGN.md`, Git blob `9e2639900ee7638cbe18227540c8ce3298f9aca3`.

- Domain authority: Agreements, entitlements and reconstitution.
- Accounting authority: Capital accounts, appropriation and dissolution treatment.
- Required evidence: Effective agreement, ownership evidence, approved entitlement and valuation.
- Acceptance: Conserve allocated totals; distinguish entitlement from recognition and settlement.
- Integration: consumer-neutral evidence references, explicit policy version and effective/recording dates; missing or ambiguous evidence produces a typed unresolved decision, not a fabricated posting. Delegate canonical mathematics and ledger integrity. Preserve existing public capabilities until migration and parity are proven.

## Npo

Evidence: `rust/crates/domains/npo/NPO-DESIGN.md`, Git blob `175c261b132152ab65ca09e6e4d1f371e2f7e8ea`.

- Domain authority: Donor restrictions, grants and programme administration.
- Accounting authority: Fund recognition and restricted resource accounting.
- Required evidence: Restriction terms, grant conditions, evidence of satisfaction and fund identifiers.
- Acceptance: No release of restriction without evidence; reconcile fund totals to authoritative balances.
- Integration: consumer-neutral evidence references, explicit policy version and effective/recording dates; missing or ambiguous evidence produces a typed unresolved decision, not a fabricated posting. Delegate canonical mathematics and ledger integrity. Preserve existing public capabilities until migration and parity are proven.

## Budgeting

Evidence: `rust/crates/domains/budgeting/BUDGETING-DESIGN.md`, Git blob `3f19b2915e039ba0c4ebb6abfd78b304439bc101`.

- Domain authority: Budgets, forecasts and appropriation controls.
- Accounting authority: Actuals and accounting comparisons.
- Required evidence: Approved budget revision, dimensions and committed snapshot.
- Acceptance: Budget changes cannot alter actuals; compare like-for-like scope and basis.
- Integration: consumer-neutral evidence references, explicit policy version and effective/recording dates; missing or ambiguous evidence produces a typed unresolved decision, not a fabricated posting. Delegate canonical mathematics and ledger integrity. Preserve existing public capabilities until migration and parity are proven.

## Environmental

Evidence: `rust/crates/domains/environmental/ENVIRONMENTAL-DESIGN.md`, Git blob `e6bbc5f2d4d874449991cffec3e4f2b1b2afaf39`.

- Domain authority: Resources, emissions, impacts and environmental obligations.
- Accounting authority: Environmental recognition, measurement policy and disclosure.
- Required evidence: Quantity, canonical units, rights, obligations and valuation evidence.
- Acceptance: Do not equate physical quantities with money; distinguish measured and estimated values.
- Integration: consumer-neutral evidence references, explicit policy version and effective/recording dates; missing or ambiguous evidence produces a typed unresolved decision, not a fabricated posting. Delegate canonical mathematics and ledger integrity. Preserve existing public capabilities until migration and parity are proven.


---

## Candidate 109: source-anchored implementation readiness

# Ownership

This file owns accounting interpretation of partnership and independent fund evidence.

# Does not own

This file does not own external disbursement or neighboring authority.

# Invariants

Observed pinned source `rust/crates/domains/accounting/src/fund_accounting.rs:81` (`pub fn list_funds<G: Graph + ?Sized>(`): The Accounting fund module has a separate list-funds operation alongside its transaction listing and net-assets calculation.

Revision 35 source observation at 2187ba166dcc (blob ff9352cf857a7ec2c8ba985e2fb07c30336b3ffc): The pinned reconciliation note is an authority design, not qualified settlement proof.
Proposed protected behavior: Record income share, partner capital, draw and liabilities under distinct accounting treatment. An appropriation for a partnership does not prove expense or satisfy private rights. Preserve evidence of actual settlement separately from posted recognition.

Reconciliation rule: Retain fund identity and declared source-owner restriction reference separately from observed Accounting fund values, preserving independent source coverage from Partnerships, NPO, Budget and Environmental owners.

# Integration

```text
authorized partner and financial evidence
   ↓
scoped partnership or accounting authority
   ↓
authorized readers and financial consumers
```

# Scalability

No semantic limit is imposed on eligible participants, effects or exact amount precision. Set per-scope resource budgets.

# Determinism

Freeze approved revisions and deterministic ordering at the entitled cut.

# Resource safety

Use Safe Rust with native bounded work. Never delete committed evidence to recover capacity.

# Errors

Distinguish missing, refused, conflict and unknown effect.

# Serialization

Bind original partnership case, scoped agreement revision, exact amounts and verified economic event receipt, with explicit cut and currency.

# Testing

File-specific proposed acceptance (NotRun): Mock fund F1 with observed Accounting fund value and two proposed source restrictions, one with no independent owner evidence; list F1 and both references distinctly, mark restriction comparison incomplete and claim no ledger posting or release.

Proposed acceptance IDs PT02, PT03, PT08, PT09 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]