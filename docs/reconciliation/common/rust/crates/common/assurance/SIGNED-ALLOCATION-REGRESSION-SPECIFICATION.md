# Batch 145 — Exact signed allocation regression specification

Evidence: inherited complete money.rs audit, pinned commit a8b5ac33941a5a008718c45c6771f0d78de503d3, blob b16044469561c837cd6dde8ab67bf3f6600dca05. No fresh fetch in this batch. Existing Money remains authoritative.

## Normative algorithm

Validate unique recipient identifiers, nonnegative exact weights, supported quantum and caller budget. Reject nonzero target with no recipients; zero target with no recipients returns empty. Reject all-zero weights unless explicit equal-weight policy is selected. Quantise target once under explicit rounding policy and preserve original minus quantised target as signed residual. Convert quantised target to signed integer quantum count T. Let N=abs(T), W=sum(weights)>0. For each recipient compute exact rational quota q=N*w/W, floor f and remainder q-f. R=N-sum(f) is an integer with 0<=R<n. Sort by descending exact remainder and ascending stable recipient identifier; increment first R floors once. Restore sign and multiply by quantum exactly. Return results in documented input order with recipient IDs, policy edition and residual. Legacy positional tie rule requires separate compatibility adapter, not a second engine.

## Proof and complexity

Sum quotas=N, so R=sum fractional remainders; each lies in [0,1), hence R<n. Incrementing R distinct floors yields exact conservation and terminates; each result differs from quota by less than one quantum (zero-remainder recipients cannot be selected when R>0 because positive remainder count exceeds R). Sign restoration gives symmetry. Exact comparisons avoid approximate ties. O(n log n) comparisons and O(n) records, excluding arbitrary integer bit complexity; charge weight normalization, multiplication, division, comparison, allocation and sorting to shared budget. No loop proportional to monetary magnitude. Cancellation/exhaustion returns typed failure without successful partial output. No posting, storage or retry ownership in Common.

## Canonical mapping

- FC-035 `src/monetary/allocation/proportional.rs`: apply allocation invariants, explicit policy and regression evidence as relevant to existing contract.

- FC-036 `src/monetary/allocation/weighted.rs`: apply allocation invariants, explicit policy and regression evidence as relevant to existing contract.

- FC-037 `src/monetary/allocation/remainder.rs`: apply allocation invariants, explicit policy and regression evidence as relevant to existing contract.

- FC-038 `src/monetary/allocation/reconciliation.rs`: apply allocation invariants, explicit policy and regression evidence as relevant to existing contract.

- FC-039 `src/monetary/validation/amount.rs`: apply allocation invariants, explicit policy and regression evidence as relevant to existing contract.

- FC-041 `src/monetary/validation/scale.rs`: apply allocation invariants, explicit policy and regression evidence as relevant to existing contract.

- FC-016 `src/numeric/rounding/quantization.rs`: apply allocation invariants, explicit policy and regression evidence as relevant to existing contract.

- FC-017 `src/numeric/rounding/residual.rs`: apply allocation invariants, explicit policy and regression evidence as relevant to existing contract.

## Executed reference checks

Python Fraction model: 13776 cases, 1–4 recipients, weights 0–3 excluding all-zero, targets -20 through 20 integer quanta. Four assertions per case: conservation, sign symmetry, quota deviation <1, zero-weight exclusion. Residual bound also checked in model. All passed. Not Rust tests; positional IDs used in oracle. No claim of resource or cancellation verification.

## Required Rust regression vectors (not executed)

| Target in quanta | Weights | Expected |
|---|---|---|
| 2 | 1,1,1 | 1,1,0 |
| -2 | 1,1,1 | -1,-1,0 |
| 3 | 0,0 | 2,1 under explicit even policy; otherwise error |
| 0 | empty | empty |
| 1 | empty | error |
| 1 | -1,2 | error |
| 1 | 0,1 | 0,1 |
| 1 | 1,1 with duplicate IDs | error |

Test arbitrary magnitudes, scales 0/2/6 and other supported scales, non-power-of-ten quantum, fractional weights, permutation invariance by stable ID, quantisation residual, budget exhaustion and cancellation. Run old nontermination reproductions only under process timeout. Verify legacy adapters and actual consumers before retirement. G2 remains open; no new identifiers or dependencies admitted.
