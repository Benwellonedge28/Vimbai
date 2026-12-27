# currency_list.rs

## As built, 2026-12-27

Takes a newer list of currencies into use when a program starts, from the file named in `VIMBAI_CURRENCY_LIST`. The engine, the engine on a device, the sync
server and the worker all call it first. `apps/store-move` does not, because it copies records and calculates nothing.

| Rule | Where it is tested |
| --- | --- |
| A good file is used, and what is new in it is said | `new_money_is_taken_from_a_file_and_a_bad_file_changes_nothing` in `rust/apps/api-server/tests/currency_list_update_http.rs` |
| A file that is missing, changed or wrong is refused with the reason, and the built-in list is used | Same test |
| No request over the network can name or send a file | There is no such route |

How to make a file is in `docs/operations/RUNBOOK.md`.
