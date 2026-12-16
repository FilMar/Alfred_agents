---
tags: [memory, vault, alfred, search, cli]
sources: [conversation, spec.json@cb6d511, review.json@cb6d511, tools/alfred/src/vault/search.rs]
---

## Decision

`alfred vault search "<words>"` is the way into the vault. It answers with at most 10 pages. Each one shows its path, its best section and a snippet. The agent then opens it with `alfred vault read <path> [section]`.

The search is on text. `Vault::search` reads every published page on each call. There is no index, no cache and no embedding.

- Case and accents do not count. A word matches the start of a word: `pianet` finds `pianeta` and `pianeti`.
- A page does not need all the words. `rarity()` gives a rare word more weight than a common one.
- A word counts 3 in the path or the page title, 2 in the section title, 1 in the text. `rank()` adds them up and keeps one section per page.

## Why

**The agent did not use the vault.** It had to know the page name, or start from `read index`. That call failed, because 19 pages are named `index`.

**An index gives no speed here.** The vault has 393 pages and 5.8 MB. A search takes about half a second on the laptop.

**Vectors help with synonyms and language, not with names.** The vault is full of names. Vectors also need chunks, a sync after each edit and a cutoff. So text came first, with a test to decide.

**The test.** Ten real prompts came from `alfred hist prompts`. The search words were fixed before the run. The bar was 8 pages of 10 in the first five results, with one retry. The result was 8 at the first try and 10 with the retry. The agent chose the prompts and judged the pages, so this is a good sign and not a neutral measure. Vectors come back if real searches fail on synonyms or language.

Known limits: when a word is in the page name, all its sections tie. The first one wins, and its snippet can be the `Fonte:` line. A common word such as `come` can still lift a wrong page.

## Cross-references

- [memory_vault_read_by_name_from_the_indexes](memory_vault_read_by_name_from_the_indexes) — how a page opens
- [memory_vault_read_from_the_deck_checkout](memory_vault_read_from_the_deck_checkout) — the files the search reads
