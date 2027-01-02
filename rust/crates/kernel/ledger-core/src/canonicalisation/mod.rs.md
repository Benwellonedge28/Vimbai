## As built, 2027-01-01

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Built: `version.rs` (`FormatVersion`: the two legacy formats and format 1; anything else is `UnsupportedVersion`), `domain_separation.rs` (`Purpose`), `contract.rs` (`CanonicalBytes`, made only inside the crate), `encoding.rs` (the one framed encoder, charged to the caller's budget, with absent and empty kept apart) and `journal_encoding.rs` (format 1 of a journal entry, with its field numbers fixed in the file's own notes). Format 1 was approved by the owner on 2027-01-01. CAN-02, 03, 04, 05, 07, 09 and 11 are tested in `the_same_facts_give_the_same_bytes_and_different_facts_different_bytes` in `src/tests.rs`. Not built: `historical_formats.rs` and `verification.rs` for the legacy formats, which stay in `src/hash_chain.rs`, and golden vectors in `test_vectors/`.

# canonicalisation: one specification for the whole module

Design only. No Rust file exists here yet and every test below is **NotRun**. This page specifies the sixteen files of
`src/canonicalisation/`, as `AGENTS.md` section 16 allows for one coherent work package. It carries section 21 of
[LEDGER-DESIGN.md](../../LEDGER-DESIGN.md) and the [commitment protocol](../../docs/specifications/protocols/COMMITMENT-PROTOCOL.md).

## Purpose and scope

Turn a checked financial record into one exact byte string, so that the same facts always give the same digest. It covers
journals, transactions, receipts, checkpoints and proofs. It produces bytes. [integrity](../integrity/mod.rs.md) hashes them.

It does not own generic number, text or date encoding (`vimbai_common`), transport formats (`adapters/wire`), storage, or which
facts Accounting must supply.

## Files

| File | Responsibility | Needs first |
| --- | --- | --- |
| `mod.rs` | Declare the modules and re-export the reviewed types. No logic | none |
| `version.rs` | `FormatVersion`. Accept only versions listed here; an unknown one is an error, never "use the latest" | `foundation/versions.rs` |
| `domain_separation.rs` | The closed list of purposes: journal, transaction, receipt, checkpoint, Merkle leaf, Merkle node, proof | `version.rs` |
| `contract.rs` | `CanonicalBytes`, holding the bytes, version, purpose and scope. Private fields; built only by `encoding.rs` or `historical_formats.rs` | `version.rs`, `foundation/scope.rs` |
| `field_rules.rs` | For each version, each field's number, type and whether it is required. Absent, null and empty stay different | `contract.rs` |
| `ordering.rs` | Fields go in ascending field number. Lines keep recorded order. Sets such as dimensions sort by encoded key; a repeated key is an error | `field_rules.rs` |
| `amount_encoding.rs` | Encode `Money` through Common's canonical decimal text. No float and no rounding | `contract.rs`, `monetary/comparison.rs` |
| `identifier_encoding.rs` | Encode an identifier with its kind, so an account id and a Book id with the same text differ | `contract.rs`, `foundation/identifiers.rs` |
| `date_encoding.rs` | Encode effective dates as `YYYY-MM-DD` and recorded instants in UTC with their stated precision. Never read a clock | `contract.rs`, `temporal/effective_date.rs` |
| `dimension_encoding.rs` | Encode each dimension as its identity, value and revision | `contract.rs`, `foundation/scope.rs` |
| `metadata_encoding.rs` | Encode only metadata the version lists as committed. Refuse any other key a caller marks as committed | `field_rules.rs` |
| `encoding.rs` | The one encoder. Combine the encoders above into framed bytes, inside the caller's budget | the encoders above, `ordering.rs` |
| `journal_encoding.rs` | Map `model/entry.rs` to journal fields, keeping repeated identical lines | `encoding.rs`, `model/entry.rs` |
| `transaction_encoding.rs` | Map operation identity, the complete effect set and the expected state | `encoding.rs`, `domain_separation.rs` |
| `historical_formats.rs` | Rebuild the exact bytes of each older format, described below | `version.rs`, `field_rules.rs` |
| `verification.rs` | Re-encode supplied facts under their recorded version and compare bytes. Uses `encoding.rs`; it has no second serializer | `historical_formats.rs`, `journal_encoding.rs`, `transaction_encoding.rs` |

## Formats already in use

These produced the hashes stored today. They must verify for ever and must never be used for a new kind of record.

| Name | Bytes hashed after the predecessor |
| --- | --- |
| `legacy-json-exact` | Compact JSON, keys sorted at every level: `description`, `entry_date`, `entry_id`, `lines`, `reference_number`, `source_module`, `status`, and `reverses_entry_id` only when the entry has one. Each line has `account`, `credit`, `debit`, `description`; amounts are six-place strings |
| `legacy-json-float` | The same without `reverses_entry_id`, with amounts written as JSON numbers |

The code that builds both today is `entry_payload` and `legacy_payload` in
`rust/crates/domains/accounting/src/ledger_book.rs`. The predecessor is hashed as its 64 hexadecimal characters, not as 32 bytes.
The field choice moves here, because Ledger Core owns it (OVL-212); Accounting keeps supplying the facts.

`legacy-json-float` needs care. The original writer went through a binary float, so verification must reproduce the shortest
decimal text that reads back as the same 64-bit value. Do that with exact integer arithmetic, so no float type enters the new
module. Until fixtures prove the replacement byte for byte, the existing function stays in use for verification only. An
unreadable stored amount is reported as damaged evidence. Today it is read as zero, and that must not be carried over.

Neither format commits the Book, currency, dimensions, recording time or line identity. A match therefore proves less than a
match under the new format, and reports must say which format was used.

## Proposed format 1

**Proposed, not active.** No writer may use it until golden vectors exist, both database backends pass, and the owner approves.

A field is written as: field number (2 bytes, big-endian), type (1 byte), length (8 bytes, big-endian), value. A list is one
field whose value is its item count (8 bytes) followed by its items, each written as a field with number zero. Every length is
explicit, so no two different records can share bytes.

| Number | Field | Notes |
| --- | --- | --- |
| 1 | purpose | from `domain_separation.rs` |
| 2 | format version | `1` |
| 3 | digest algorithm | from `integrity/algorithm_reference.rs` |
| 4 | scope | Book, and organisation where there is one |
| 5 | sequence | position in this Book's history |
| 6 | predecessor | 32 raw bytes |
| 7 | record | the fields of the journal, transaction, receipt or checkpoint |

A journal record commits: entry id, operation id, effective date, recording time, description, reference, source module, status,
the id of any entry it reverses, the policy revision, and each line's id, account identity, debit, credit, currency, description
and dimensions. `field_rules.rs` fixes their numbers when format 1 is approved. A fact outside the list is an annotation and must
be reported as uncommitted.

## Inputs, outputs and errors

Input is a record already checked by `validation`, a version, and a cumulative budget from `resource_management`. Output is
`CanonicalBytes` or one of: `UnsupportedVersion`, `MissingRequiredField`, `UnexpectedField`, `DuplicateKey`,
`UnencodableValue`, `BudgetExhausted`. Errors name the field, never its value. No partial bytes are returned.

## Invariants

- The same facts and version give the same bytes on every platform (LC-033, LC-044).
- Different facts under one version give different bytes.
- Amounts never pass through a float (LC-002) and are never rounded (LC-004). A value the journal's six-place contract cannot hold
  is refused earlier, by the posting boundary.
- Historical bytes are rebuilt, never "upgraded" (LC-033, LC-034).

Encoding is pure, has no shared state, and may stream to a digest so a very large entry needs no second copy.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| CAN-01 | Same entry, map keys supplied in a different order | identical bytes |
| CAN-02 | `1.50` and `1.500000` under format 1 | identical bytes |
| CAN-03 | Two lines swapped | different bytes |
| CAN-04 | Two identical 25.00 lines against one 50.00 line | different bytes |
| CAN-05 | Missing, null and empty description | three different outcomes, as `field_rules.rs` states |
| CAN-06 | Text `ab` then `c` against `a` then `bc` | different bytes |
| CAN-07 | Same entry in two Books | different bytes under format 1 |
| CAN-08 | Stored entries in both legacy formats | original hashes reproduced exactly |
| CAN-09 | Version `99` | `UnsupportedVersion` |
| CAN-10 | Legacy entry with an unreadable amount | damaged evidence, not zero |
| CAN-11 | Budget too small | `BudgetExhausted` and no bytes |

One fixed legacy vector, computed outside the Rust code: predecessor of 64 zeros and payload
`{"description":"Groceries","lines":[]}` hash to `a971c95b7c55e10c29e5685eed7d07d9889ffc1fec16c0a4e3c00f160fbf6d14`.

**Ready to freeze when** the format 1 field numbers are approved, golden vectors are in `test_vectors/canonicalisation/`, and
CAN-08 passes on real stored entries.
