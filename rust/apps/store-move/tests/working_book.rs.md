# working_book.rs

A business Book is used, moved, compared, and used again where it arrived, once into SQLite and once into PostgreSQL.

| What is used | What is checked after the move |
| --- | --- |
| A chart and two months of wages | The next month posts, a month already posted is refused, and the journal's chain is valid |
| Three months of leave written at one moment | The next month carries on from the last balance |
| A store holding only leave | It is not taken for an empty destination |

The PostgreSQL case needs `VIMBAI_TEST_POSTGRES` and skips without it.
