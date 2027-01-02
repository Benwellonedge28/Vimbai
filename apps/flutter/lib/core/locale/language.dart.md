# core/locale/language.dart

## As built, 2027-01-01

`context.sayWith` says a sentence with parts filled in, such as "Due on {day}". The English sentence, parts and all, is what is looked up, so a
language can put the parts in its own order. Every translated sentence must keep exactly the parts its English has, and a test checks this for
every entry in each language. The pages for sales paid over time, economic events and the reporting standard now say all their words this way.

| Rule | Where it is tested |
| --- | --- |
| Every word a page says through `context.say` or `context.sayWith` has its words in each language | "every word a page says has its words in each language" in `apps/flutter/test/core/locale/language_test.dart` |
| Every translated sentence keeps the same parts to fill in | "every translated sentence keeps the same parts to fill in" in `apps/flutter/test/core/locale/language_test.dart` |
| A sentence with parts is said in the chosen language | "a sentence with parts is said in the chosen language" in the same file |

## As built, 2026-12-28

`Language`, the language the app is shown in, kept on the phone; `LanguageScope`, which puts it where every page can reach it; and `context.say`,
`context.numbers` and `context.amount`. A word the language does not have falls back through its parents to English, never blank. Until a person
chooses, the phone's own language is used when it is held, and English otherwise.

| Rule | Where it is tested |
| --- | --- |
| Every service of every kind of Book has its words in each language | "every service of every kind of Book has its words in each language" in `apps/flutter/test/core/locale/language_test.dart` |
| A region uses its language and a word not held falls back to English | "a region uses its language and a word not held falls back to English" in the same file |
