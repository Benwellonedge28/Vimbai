# lifecycle/reconciliation/incomplete_disclosure.rs

Design only. The Rust file does not exist and every test is **NotRun**. Kept from section 41 of the earlier design.

## Purpose and scope

Work out what happened when sharing identity details with someone was interrupted, for example by a lost connection. It never sends anything. The
decision to share is in `privacy/disclosure/`, and delivery belongs to the part that carries the message.

## Interface (names provisional)

`reconcile_disclosure(operation_id, delivery_evidence, current_permission) -> DisclosureOutcome`

Outcomes: `NotSent`, `Delivered`, `PartlyDelivered` with the fields that arrived, or `Unknown`.

## Rules

- No evidence of delivery means `Unknown`. It is not "sent" and not "failed".
- A retry uses the first operation's id and needs permission that holds now. Permission withdrawn since then stops it.
- What has already arrived cannot be recalled. It is recorded as disclosed even if permission is withdrawn later.
- The record names the fields, the recipient and the purpose, never the values.

Errors: `UnknownOperation`, `RecipientMismatch`, `PermissionWithdrawn`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| IDS-01 | Connection lost before a reply | `Unknown`, nothing sent again |
| IDS-02 | Receipt for 2 of 3 fields | `PartlyDelivered` naming the two |
| IDS-03 | The same, permission then withdrawn | retry refused, the two fields stay on record |
| IDS-04 | Receipt from another recipient | `RecipientMismatch` |
| IDS-05 | Asked twice with the same evidence | the same outcome |
