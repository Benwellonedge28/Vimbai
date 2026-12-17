# Report calculation facade

Pinned source: [rust/crates/calculations/reporting/src/lib.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/reporting/src/lib.rs). Git blob `d44c243e2b413fed5e0630036d0ed3589c77b0e3`.

**Observed at the pin.** Exports nine modules; JSON helpers delegate document generation, project calculations, ESG and XBRL to respective modules.

**Implementation and preservation contract.** Preserve existing exports and passthrough shapes. No scheduled run, submission, paid result, or transport delivery is created by wrapper.

**Acceptance and floor.** Compare wrapper outputs and errors to same direct inputs, including unknown document type; check zero persistence.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).


## Batch 104 readiness rider: Do not promote computation evidence into publication

[Review scope](../../../../../review/BATCH-104-REPORT-PUBLICATION-PERIOD-CLOSE.md). Existing design and scoped repository observations reconciled in this reporting and period-close packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `d44c243e2b413fed5e0630036d0ed3589c77b0e3`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Calculations owns versioned pure wrappers; Reporting owns artifact lifecycle.

**Typed input and preconditions:** Supported MethodId and version, CanonicalPayload, scoped source revision set and configured budget.

**Required result:** Preserve JSON adapter shape and add qualified computation evidence that binds output to inputs. Consume it as one dependency, not final approval, delivery, or submission.

**Failure/no-effect boundary:** Unsupported method returns a typed failure without publication record. Reuse computations only when immutable dependencies match.

**Acceptance cases (NotRun):**

- B104-30-A: Checklist and calculation successes with no artifact receipt leave report unpublished.
- B104-30-B: Changing one input revision invalidates cached computation evidence even when the rounded output is identical.
