# reversal.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

| Rule | Where it is tested |
| --- | --- |
| A reversal mirrors the entry to the last digit. It used to pass within a billionth, and large amounts lost their cents | `the_smallest_difference_is_not_a_mirror` |
| Every line has its mirror, also when an account is used twice | `exact_mirror_checks_precision_and_multiplicity` |

**Contract:** TRUST6-111 · **Owner lane:** Ledger Core · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/kernel/ledger-core/src/reversal.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Compare exact mirrored account, side and amount multiset including duplicate line multiplicity. Writer enforces original identity and unique authorized effect.

## Boundary and compatibility

Core owns exact journal validation, reversal rules and integrity primitives under the pinned responsibility split. Pure validation is not evidence of a committed writer effect. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

InvalidReversalMirror on any non-equivalent line. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-111-A1

Drop one identical original debit from mirror and adjust another line to balance; exact mirror still refuses. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 101 readiness rider: Exact immutable contra

[Review scope](../../../../../review/BATCH-101-READINESS-DEPTH.md). Source-path identity: pinned blob `88b7bf2d04fd341db02e9782c07f6d00bb86bd7a`. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Core defines inverse validation; Accounting selects effective date/authority; durable writer owns effect.

**Typed input and preconditions:** OriginalReceipt, ExactLegSet, ProposedContra, ExpectedOriginVersion, Currency.

**Required result:** Reverse directions exactly with original amounts and approved dimensions; preserve original journal and reference.

**Failure/no-effect boundary:** Do not qualify modified amount as exact contra or use an uncommitted proposal as original.

**Acceptance cases (NotRun):**

- B101-04-A: Original Dr12.34/Cr12.34 reverses with both original amounts and swapped sides.
- B101-04-B: A .01 change or unrelated Book is refused; no stored update.


## Batch 104 readiness rider: Distinguish exact reversal from adjustment

[Review scope](../../../../../review/BATCH-104-REPORT-PUBLICATION-PERIOD-CLOSE.md). Existing design and scoped repository observations reconciled in this reporting and period-close packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `88b7bf2d04fd341db02e9782c07f6d00bb86bd7a`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Ledger Core validates reversal structure; Ledger Services applies posting authority.

**Typed input and preconditions:** OriginalExactLines, ProposedExactLines, original receipt digest and versioned classifier.

**Required result:** An exact reversal is a multiset of per-account lines with debit and credit swapped, preserving multiplicities; other corrections require separate authorized class.

**Failure/no-effect boundary:** Any amount, account or multiplicity difference is not exact reversal. Numerical proof does not bypass period fence.

**Acceptance cases (NotRun):**

- B104-18-A: Permuted exact duplicate lines pass pure multiset comparison.
- B104-18-B: Swap in an equal amount from another account: exact reversal proof fails.


## Line-preserving mirror evidence for reversals

### Ownership

This file owns pure exact comparison of original and proposed reversing movements.

### Does not own

This file does not own admitting financial authority, creating receipts or assigning replacement accounts.

### Invariants

Keep existing multiset mirror check; qualified reversal additionally receives an authorized mapping to original stable line identities at the original journal revision. Preserve repeated identical-value line multiplicity and currency; aggregate equality and wrong-account reuse do not qualify. Core supplies validation, never commits by this result alone.

### Integration

~~~text
Original qualified movement set and proposed linked reversal
   ↓
Line-preserving mirror evidence for reversals
   ↓
Ledger Services admission decision
~~~

### Scalability

Verify large linked sets with bounded indexed work, not dedupe-by-amount.

### Determinism

Freeze original identity and revision; reordering does not alter a valid line mapping.

### Resource safety

Use exact Money and no quote-rate assumptions, and leave original journal unchanged.

### Errors

MissingMirrorLine, OriginalLinkMismatch, CurrencyMismatch.

### Serialization

Original journal/line IDs, intended reversal mapping, exact movements and validation disposition.

### Testing

**Proposed; NotRun.** Two identical original debits need two separately linked reversal credits. Reusing the same source line twice fails even when the amount totals match.
