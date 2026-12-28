# Contributing to collections

Thanks for helping! collections is BinX's package for the data structures that the language doesn't have built in: sorted maps and sets, queues, heaps, sets of bits, trees of texts.

## Reporting a problem or an idea

Questions and open-ended ideas go to the [discussions board](https://github.com/orgs/binx-lang/discussions), shared by every BinX repository. For a bug or a concrete change, use the issue forms: they ask for what's needed to act on it (the structure, what you did to it, what you expected, `binx --version`). Search the issues first; it may already be there. A security problem (a crash or a hang on hostile input) goes to GitHub's private [Report a vulnerability](https://github.com/binx-packages/collections/security/advisories/new) form, never a public issue.

## Pull requests

Every change comes with a test, and `./test.sh` passes: it runs the tests and requires every line of the package to run. Format with `binx fmt`, and say what changed in the README. A change that touches speed comes with the numbers of `bench/collections_bench.bx` before and after.

### A new structure

It answers a question that none of the others does, and the README's "Which one?" says which. Its methods are named as those of a List and a Map. It has a test beside a plain List or Map with thousands of random changes, and a line in `tests/cost_test.bx`.

### Changes in place

BinX copies a value when it changes while somebody else holds it. These work in place:

- `self.items[i].keys.push(key)`, and other changes through a path of fields and places
- `self.items = changed(self.items, ...)`, where `changed` starts with `var out = items`
- `f(self.items.remove_at(i))`, which gives `f` the only copy
- `var list = self.held[key] ?? []`, a change, and `self.held[key] = list`, for a Map's value or a List's item

These copy everything, at each change:

- `var items = self.items`, a change, and `self.items = items`, for a whole field (with `self.items = []` right after the first, it's in place)
- `let item = self.items[i]`, and `self.items[i] = f(item)`, when `item` holds a list

The answers are right in both, so only `cost_test.bx` sees the difference.

Two habits save time in the small functions: `self.slots[key] ?? -1` instead of a `match`, which makes an optional, and an `order` that is asked for once in a function instead of being handed on.

For anything bigger than a fix, open an issue first. One pull request per change.

Everything else (how to behave, what makes a good change) is in the [BinX contributing guide](https://github.com/binx-lang/compiler/blob/main/CONTRIBUTING.md).

## License of contributions

This repository is licensed under the [Apache License, Version 2.0](LICENSE). By sending a pull request, you agree that your contribution is licensed the same way (section 5 of the license), including its patent grant. Only send code you wrote yourself, or code whose license allows it.
