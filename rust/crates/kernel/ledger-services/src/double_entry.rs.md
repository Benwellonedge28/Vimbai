# double_entry.rs design contract

**Contract:** TRUST6-114 · **Owner lane:** Ledger Services · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/kernel/ledger-services/src/double_entry.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Supply nonpersistent entry reference/templates; delegate exact balanced-line validation to Ledger Core; keep compatibility suggestions clearly non-executable.

## Boundary and compatibility

Services remains consumer-independent. It supplies scoped routing, diagnostic and orchestration services without replacing the Ledger Core rules or owner receipt. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

EntrySuggestionUnqualified does not become a committed decision. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-114-A1

Equal and one-cent unequal fixture uses exact Core validation and has zero writes. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 101 readiness rider: Service result and authoritative posting

[Review scope](../../../../../review/BATCH-101-READINESS-DEPTH.md). Source-path identity: pinned blob `3f89c2cd775d69d1e962edc0f2ae17e27e98a1e3`. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Only the selected durable writer owner can certify immutable effect. Preserve existing service helpers.

**Typed input and preconditions:** ApprovedIntentDigest, PostingOpId, ValidatedLines, StorageCapability.

**Required result:** New protected flow must persist replay record, exact lines and receipt either together or not at all.

**Failure/no-effect boundary:** Nonatomic compatibility backend cannot claim protected behavior; possible commit with lost reply remains Unknown.

**Acceptance cases (NotRun):**

- B101-06-A: Crash precommit gives no lines or receipt.
- B101-06-B: After commit response loss resolves original receipt without new journal.


## Batch 104 readiness rider: Bind pure validation to proposed journal bytes

[Review scope](../../../../../review/BATCH-104-REPORT-PUBLICATION-PERIOD-CLOSE.md). Existing design and scoped repository observations reconciled in this reporting and period-close packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `3f89c2cd775d69d1e962edc0f2ae17e27e98a1e3`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Ledger Core validates mathematics; Ledger Services owns commit.

**Typed input and preconditions:** BookScope, ChartRevision, Currency, CanonicalLines, LineDigest, RuleRevision.

**Required result:** NumericalValidation seals an exact content digest and arithmetic result. It does not carry posting authorization or period write permission.

**Failure/no-effect boundary:** Any changed line invalidates prior validation. Do not update journal or period from validation only.

**Acceptance cases (NotRun):**

- B104-16-A: Balanced lines can validate mathematically in a closed period and still fail posting.
- B104-16-B: Increase one debit by one minor unit; old proof does not apply and new validation fails balance.


## Batch 110 readiness rider: Verify exact kernel balance through recovered ledger

[Review scope](../../../../../review/BATCH-110-BACKUP-RECOVERY-PACKET.md). Existing design and scoped repository observations reconciled in this backup and recovery packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `3f89c2cd775d69d1e962edc0f2ae17e27e98a1e3`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Ledger Core mathematical authority; Ledger Services reports effect

**Typed input and preconditions:** BookScope, cut, native currency, original exact debit/credit and source evidence; pinned validate_entry delegates to Ledger Core exact validator..

**Required result:** Apply exact existing kernel rule and retain discrepancy separately for historic data review. Qualified restoration does not synthesize balancing legs.

**Failure/no-effect boundary:** Do not import separate control-account tolerance into posting proof or balance across currencies.

**Acceptance cases (NotRun):**

- B110-18-A: 100.001 versus 100.000 fails exact gate without fabricated offset.
- B110-18-B: Gap across two different native currencies remains two independent failed checks even if totals cancel arithmetically.


## Reference validation is not durable posting

### Ownership

This file owns Exact validation result and vocabulary.

### Does not own

This file does not own Committing journals or changing Ledger Core.

### Invariants

Keep reference functions non-storing; a valid entry shape does not certify creation. Require current scoped owner receipt with matching operation and journal identities.

### Integration

~~~text
Proposed balanced entry
   ↓
Reference validation is not durable posting
   ↓
Accounting and Ledger callers
~~~

### Scalability

Bound validation resources by policy.

### Determinism

Pin exact debit/credit basis.

### Resource safety

No write on validation alone.

### Errors

InvalidBalance, OwnerReceiptMissing.

### Serialization

Validation and independently scoped owner receipt as separate facts.

### Testing

**Proposed; NotRun.** Same balanced amounts with wrong receipt IDs fail qualification.
