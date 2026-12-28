# collections

The data structures [BinX](https://binx-lang.org) doesn't have built in: sorted maps and sets, queues, heaps, sets of bits, trees of texts. PHP does nearly everything with one array; here each job has a structure that does it quickly, also with a million entries.

```binx
import collections.{SortedMap}

fn main() {
  var prices: SortedMap[String, Int] = SortedMap()
  prices.put("latte", 525)
  prices.put("croissant", 350)
  prices.put("mocha", 600)

  print(prices.keys().join(", "))                             // croissant, latte, mocha
  print(prices.from("d").before("m").keys().join(", "))       // latte
  print(prices.after("latte").len())                          // 1
}
```

- **Named like BinX's own.** What a List and a Map call `len`, `has`, `push`, `first`, `keys`, these call the same.
- **Values, like a List.** A copy is a copy, and costs nothing until one of the two changes.
- **Changes are made in place.** One change costs the same few steps among a thousand entries or a million, and [a test](tests/cost_test.bx) keeps it so.
- **They go in your types.** `prices: SortedMap[String, Int] = SortedMap()` is a field like any other.
- **Own order, own types.** Sorted structures take numbers, texts, times, and any type of yours that says which of two goes first.

## Installing

```sh
binx add github.com/binx-packages/collections
```

## Contents

- [Which one?](#which-one)
- [What they share](#what-they-share)
- Always in order: [SortedMap](#sortedmap), [ranges](#ranges), [cursors](#cursors), [an order of your own](#an-order-of-your-own), [SortedSet](#sortedset)
- Found by a key: [Set](#set), [IndexedMap](#indexedmap), [MultiMap](#multimap), [TwoWayMap](#twowaymap)
- Who's next: [Deque](#deque), [RingBuffer](#ringbuffer), [Heap](#heap), [PriorityQueue](#priorityqueue)
- Others: [BitSet](#bitset), [RadixTree](#radixtree), [Slab](#slab)
- [JSON](#json)
- [Compared with Go and Rust](#compared-with-go-and-rust)
- [Limits](#limits)
- [Speed](#speed)
- [Tests](#tests)

## Which one?

| You need | Take | In PHP you would |
|---|---|---|
| Entries always in order, a range of them, the nearest one | `SortedMap`, `SortedSet` | `ksort` after every change |
| Each thing once: have I seen it? | `Set` | an array with the things as keys |
| A map where you also ask for entry number 5, or move one | `IndexedMap` | `array_keys`, `array_splice` |
| Several values for a key | `MultiMap` | `$orders[$name][] = $id` |
| To find from either side: code to city, city to code | `TwoWayMap` | two arrays, or `array_flip` |
| A waiting line, or the last actions to undo | `Deque` | `SplQueue`, `array_shift` |
| The last 100 lines, whatever comes | `RingBuffer` | an array and `array_shift` |
| The smallest one each time | `Heap` | `SplMinHeap` |
| Who's next, and priorities that change | `PriorityQueue` | `SplPriorityQueue`, which can't change one |
| Many small numbers: free seats, ids seen | `BitSet` | `gmp_setbit`, or an array |
| Texts by how they start: phone prefixes, routes, autocomplete | `RadixTree` | a loop with `str_starts_with` |
| A number for each thing you leave | `Slab` | `$list[] = $thing`, then `array_key_last` |

**You may not need any.** BinX's `Map` already keeps the order in which its keys arrived, as a PHP array does. Replacing a value keeps its place; removing a key and adding it again moves it to the end. A `List` is already quick at its end, so it's a good stack.

## What they share

The methods that change a structure stand on a line of their own, on a `var`, and give nothing back. So taking the first one is two lines: ask, then remove.

```binx
var line: Deque[String] = Deque.of(["Ana", "Luc"])
while line.len() > 0 {
  print(line.first() ?? "")
  line.remove_first()
}
```

Asking for something that isn't there gives `none`, and removing it does nothing: neither is an error. What stops the program is what stops it with a List, a place that doesn't exist: `line.set(9, "Eva")` says `the Deque has no place 9: it has 0 items`.

`change` is for a value that is worked out from the one before. It works where the value is, so a List inside isn't copied, as it would be if you took it out with `get` and put it back:

```binx
let add = fn(lines: List[String]) -> List[String] {
  var out = lines
  out.push("latte")
  out
}
var orders: SortedMap[Int, List[String]] = SortedMap()
orders.change(17, [], add)
orders.change(17, [], add)
orders.get(17)                                  // ["latte", "latte"]
```

Two structures with the same things in them can hold them differently inside, so `==` doesn't compile, except between two `Set`s, `MultiMap`s or `TwoWayMap`s. Compare what they give, `a.entries() == b.entries()`, or ask `a.same_as(b)` of sets.

## SortedMap

A map whose keys are always in order, whatever order they arrive in: a price list by code, a calendar by date, scores.

```binx
var days = SortedMap.of([Entry("2026-07-01", 4), Entry("2026-06-24", 2), Entry("2026-12-25", 9)])
days.keys()                                     // ["2026-06-24", "2026-07-01", "2026-12-25"]
days.get("2026-07-01")                          // 4
days.first()                                    // Entry("2026-06-24", 2)
days.floor("2026-10-01")                        // Entry("2026-07-01", 4)
days.ceiling("2026-10-01")                      // Entry("2026-12-25", 9)
days.position("2026-12-25")                     // 2
days.at(1)                                      // Entry("2026-07-01", 4)
```

An `Entry` is a `key` and a `value`.

| | |
|---|---|
| `SortedMap.of(entries)` | from a list of entries; with the same key twice, the later one stays |
| `len()`, `has(key)`, `get(key)` | as in a Map |
| `put(key, value)`, `put_all(entries)` | adds, or replaces the value |
| `change(key, missing, f)` | the value becomes `f(value)`; a missing key starts from `missing` |
| `remove(key)`, `remove_first()`, `remove_last()`, `clear()` | |
| `remove_between(from, to)` | removes from one key up to another, which stays |
| `keep(wanted)` | keeps the entries for which `wanted(key, value)` says yes |
| `first()`, `last()` | the entries at the ends |
| `floor(key)` | the last entry up to this key: the price in force on a day |
| `ceiling(key)` | the first entry from this key on: the next departure |
| `lower(key)`, `higher(key)` | the same, without the key itself |
| `at(i)` | the entry number `i`, from 0 |
| `position(key)` | its number: the rank of a player |
| `keys()`, `values()`, `entries()` | lists, in order |
| `fold(start, step)` | one answer from all: `step(so far, key, value)` |
| `range()`, `from(key)`, `after(key)`, `before(key)`, `through(key)`, `backwards()` | a part of it: see below |
| `cursor()` | one entry at a time: see below |

### Ranges

A range is a part of a sorted map. Making one costs a search, however many entries are in it, and nothing is read until you ask.

```binx
var m: SortedMap[Int, String] = SortedMap()
for i in 0..100 {
  m.put(i, "page {i}")
}
m.from(97).keys()                               // [97, 98, 99]
m.after(97).keys()                              // [98, 99]
m.from(10).before(13).keys()                    // [10, 11, 12]
m.from(10).through(13).keys()                   // [10, 11, 12, 13]
m.backwards().limit(3).keys()                   // [99, 98, 97]
m.from(20).skip(5).limit(2).values()            // ["page 25", "page 26"]
m.from(10).before(90).len()                     // 80
```

| | |
|---|---|
| `from(key)`, `after(key)`, `before(key)`, `through(key)` | narrower; `after` and `before` leave the key out |
| `backwards()` | the other way round |
| `skip(n)`, `limit(n)` | without the first `n`, and at most `n`: a page of a list |
| `len()`, `first()`, `last()`, `keys()`, `values()`, `entries()`, `fold(start, step)` | as in the map |
| `collect()` | a sorted map of its own |
| `cursor()` | one entry at a time |

In a range that goes `backwards()`, `from` and `before` still speak of the keys' order: `m.backwards().before(50)` starts at 49.

### Cursors

`keys()` and `entries()` make a list. To walk through many entries without one, `fold` is the quickest, and a cursor is for walks that stop halfway, or that go through two maps at once:

```binx
var stock = SortedMap.of([Entry("bagel", 0), Entry("latte", 9), Entry("mocha", 0)])
var c = stock.cursor()
while c.here() {
  if c.value() == 0 {
    stock.remove(c.key())
  }
  c.next()
}
stock.keys()                                    // ["latte"]
```

A cursor walks the map as it was when it was made, so changing the map meanwhile is safe. Ask `here()` before `key()` and `value()`: past the end they stop the program.

### An order of your own

`order` says which of two keys goes first:

```binx
var scores: SortedMap[Int, String] = SortedMap(order: fn(a: Int, b: Int) => a > b)
scores.put(70, "Ana")
scores.put(95, "Luc")
scores.values()                                 // ["Luc", "Ana"]
```

Two keys where neither goes before the other are the same key.

A type of yours becomes a key by implementing `Sortable`, which asks one question:

```binx
import collections.{Sortable, SortedMap}

type Table implements Sortable[Table] {
  floor: Int
  number: Int

  fn before(self, other: Table) -> Bool {
    self.floor != other.floor ? self.floor < other.floor : self.number < other.number
  }
}
```

`Int`, `Float`, `Decimal`, `String` and `time.Time` have it. Texts are in the order of their bytes, as in a List's `sort`, so `Z` goes before `a`, and `É` after `z`. A `NaN` goes last.

`width` is how many entries are kept side by side: 16, 32, 64 (the usual one), 128 or 256. `SortedMap(width: 16)` copies less when a map with copies changes; a wide one reads long ranges a little quicker.

## SortedSet

The keys of a sorted map, without the values.

```binx
let closed = SortedSet.of(["2026-12-25", "2026-07-01", "2026-06-24"])
closed.items()                                  // ["2026-06-24", "2026-07-01", "2026-12-25"]
closed.ceiling("2026-07-02")                    // "2026-12-25"
closed.has("2026-07-01")                        // true
```

It has the methods of `SortedMap`, with items instead of entries: `of`, `len`, `has`, `add`, `add_all`, `remove`, `first`, `last`, `remove_first`, `remove_last`, `floor`, `ceiling`, `lower`, `higher`, `at`, `position`, `items`, `keep`, `remove_between`, `clear`, and the same ranges and cursors, where the items are the `keys()`. And those of a [Set](#set): `union`, `intersect`, `diff`, `symmetric_diff`, `has_all`, `has_any`, `same_as`.

## Set

Each thing once, in the order they arrived: the tags of a post, the visitors of a day.

```binx
var tags = Set.of(["coffee", "montreal", "coffee"])
tags.add("winter")
tags.has("winter")                              // true
tags.items()                                    // ["coffee", "montreal", "winter"]
tags.intersect(Set.of(["winter", "summer"])).items()    // ["winter"]
```

| | |
|---|---|
| `Set.of(items)`, `len()`, `has(item)`, `items()` | |
| `add(item)`, `add_all(items)`, `remove(item)`, `keep(wanted)`, `clear()` | |
| `union(other)` | what is in one or the other |
| `intersect(other)` | what is in both |
| `diff(other)` | what is in this one only |
| `symmetric_diff(other)` | what is in one of them and not in both |
| `has_all(other)`, `has_any(other)` | are all, or some, of the other's in this one? |
| `same_as(other)` | the same items, whatever their order |

Its items are `Int` or `String`, as the keys of a Map. For others there's `SortedSet`.

## IndexedMap

A Map whose entries also have a number, and that can be put in another order.

```binx
var visits = IndexedMap.of({"/": 90, "/menu": 12, "/about": 40})
visits.at(1)                                    // Entry("/menu", 12)
visits.position("/about")                       // 2
visits.sort_by(fn(_page, n) => n)
visits.keys()                                   // ["/menu", "/about", "/"]
visits.remove("/menu")
visits.key_at(0)                                // "/about"
```

| | |
|---|---|
| `IndexedMap.of(map)`, `to_map()` | from a Map, and back |
| `len()`, `has(key)`, `get(key)`, `keys()`, `values()`, `entries()` | |
| `put(key, value)`, `change(key, missing, f)` | a new key goes to the end |
| `at(i)`, `key_at(i)`, `position(key)`, `first()`, `last()` | by number |
| `remove(key)`, `remove_first()`, `remove_last()`, `keep(wanted)`, `truncate(n)`, `clear()` | the others stay in order |
| `swap_remove(key)` | quicker: the last entry takes its place |
| `move_to_end(key)` | |
| `insert_at(i, key, value)` | in the middle: it moves the ones after it, as in a List |
| `sort_by(by)`, `sort_with(before)`, `reverse()` | `by(key, value)`, `before(entry, entry)` |

It makes a cache that forgets what wasn't used for longest (LRU), in a few lines:

```binx
var pages: IndexedMap[String, String] = IndexedMap()
for page in ["/menu", "/about", "/menu", "/hours"] {
  pages.put(page, "<h1>{page}</h1>")
  pages.move_to_end(page)
  if pages.len() > 2 {
    pages.remove_first()
  }
}
pages.keys()                                    // ["/menu", "/hours"]
```

## MultiMap

Several values for each key: the orders of each customer.

```binx
var orders: MultiMap[String, Int] = MultiMap()
orders.add("Ana", 17)
orders.add("Luc", 18)
orders.add("Ana", 23)
orders.get("Ana")                               // [17, 23]
orders.get("Bob")                               // []
orders.len()                                    // 3
orders.remove_where("Ana", fn(id) => id == 17)
orders.to_map()                                 // {"Ana": [23], "Luc": [18]}
```

`MultiMap.of(map of lists)`, `len()` (of all the values), `has(key)`, `get(key)`, `first(key)`, `add(key, value)`, `put(key, values)` (instead of those it had), `remove(key)`, `remove_where(key, unwanted)`, `keys()`, `values()`, `to_map()`, `clear()`. A key without values isn't kept.

## TwoWayMap

Found from either side, and each value has one key.

```binx
var airports = TwoWayMap.of({"YUL": "Montreal", "YQB": "Quebec"})
airports.get("YUL")                             // "Montreal"
airports.key_of("Quebec")                       // "YQB"
airports.put("YMX", "Montreal")
airports.has("YUL")                             // false
```

The last line is the one to know: a value that gets another key leaves the first one. `len()`, `has(key)`, `has_value(value)`, `get(key)`, `key_of(value)`, `put(key, value)`, `remove(key)`, `remove_value(value)`, `keys()`, `values()`, `flip()`, `to_map()`, `clear()`.

## Deque

A list that is quick at both ends. `remove_at(0)` on a List moves all the others; a Deque moves none.

```binx
var line = Deque.of(["Ana", "Luc"])
line.push("Eva")
line.push_first("Bob")
line.first()                                    // "Bob"
line.remove_first()
line.remove_last()
line.to_list()                                  // ["Ana", "Luc"]
```

| | |
|---|---|
| `Deque.of(items)`, `to_list()`, `len()`, `clear()` | |
| `push(item)`, `push_all(items)`, `push_first(item)` | |
| `first()`, `last()`, `at(i)` | `none` when it isn't there |
| `remove_first()`, `remove_last()` | |
| `set(i, item)`, `insert(i, item)`, `remove_at(i)`, `slice(a, b)` | by place, as in a List: one that doesn't exist stops the program |
| `rotate(n)` | the first `n` go to the end; a negative one brings them back |

## RingBuffer

The last so many things: when it's full, a new one takes the place of the oldest. It never grows.

```binx
var log: RingBuffer[String] = RingBuffer.of_size(3)
for what in ["open", "coffee", "milk", "till"] {
  log.push(what)
}
log.to_list()                                   // ["coffee", "milk", "till"]
log.latest(2)                                   // ["milk", "till"]
```

`RingBuffer.of_size(n)`, `len()`, `is_full()`, `push(item)`, `first()` (the oldest), `last()`, `at(i)`, `latest(n)`, `remove_first()`, `to_list()`, `clear()`.

## Heap

Give it things in any order, and the first one is always the smallest. It's quicker than keeping a list sorted, because only the first has to be known.

```binx
var alarms = Heap.of([900, 730, 815])
alarms.push(700)
alarms.first()                                  // 700
alarms.remove_first()
alarms.sorted()                                 // [730, 815, 900]
```

`Heap(order: fn(a: Int, b: Int) => a > b)` gives the largest first, and [a type of yours](#an-order-of-your-own) goes in one too. `Heap.of(items)`, `len()`, `first()`, `push(item)`, `push_all(items)`, `remove_first()`, `replace_first(item)` (quicker than removing and adding), `sorted()`, `to_list()` (in no order), `clear()`. Equal items come out in any order.

The ten largest of a million, holding ten: push each one, and remove the first when there are eleven.

## PriorityQueue

Who's next, where each has a name and a priority that can change. The smallest priority goes first, and among equals the one that came first.

```binx
var kitchen: PriorityQueue[String, Int] = PriorityQueue()
kitchen.put("order 17", 20)
kitchen.put("order 18", 10)
kitchen.first()                                 // "order 18"
kitchen.put("order 17", 5)
kitchen.first()                                 // "order 17"
kitchen.keys()                                  // ["order 17", "order 18"]
```

| | |
|---|---|
| `put(key, priority)` | adds, or gives another priority; it keeps its turn among equals |
| `put_if_sooner(key, priority)` | only when it's new or goes earlier: the shortest way in a map of streets |
| `first()`, `first_entry()`, `remove_first()` | who's next, alone or with its priority |
| `len()`, `has(key)`, `priority(key)`, `remove(key)`, `clear()` | |
| `keys()`, `entries()` | all, in the order they'd come out |

The largest first: `PriorityQueue(order: fn(a: Int, b: Int) => a > b)`. The keys are `Int` or `String`, the priorities anything a `SortedMap` takes as a key.

## BitSet

Numbers from 0 up, one bit each: which seats are taken, which ids were seen. A million of them side by side take 125 KB, where a List takes 8 MB.

```binx
var seats = BitSet()
seats.add_range(1, 5)
seats.remove(3)
seats.items()                                   // [1, 2, 4]
seats.has(4)                                    // true
seats.next_free(1)                              // 3
seats.count_between(0, 3)                       // 2
```

| | |
|---|---|
| `BitSet.of(numbers)`, `BitSet.between(a, b)` | `b` is left out, as in `a..b` |
| `len()`, `has(n)`, `items()`, `first()`, `last()` | |
| `add(n)`, `add_all(numbers)`, `remove(n)`, `flip(n)`, `add_range(a, b)`, `remove_range(a, b)`, `clear()` | |
| `next(n)`, `previous(n)`, `next_free(n)` | the nearest one from `n` on, `n` included |
| `count_between(a, b)` | |
| `union`, `intersect`, `diff`, `symmetric_diff`, `has_all`, `has_any`, `same_as` | as in a [Set](#set), 64 numbers at a time |
| `to_bytes()`, `BitSet.from_bytes(data)` | to keep it in a file; number 0 is the lowest bit of the first byte |
| `fits(n)`, `limit` | see below |

It takes as much memory as its largest number needs: 16 million alone takes 2 MB. So it has a limit, 16,777,216 unless you say another, and adding a number outside it stops the program. Ask `fits(n)` first about one that comes from outside.

```binx
let small = BitSet(limit: 1_000)
small.fits(999)                                 // true
small.fits(1_000)                               // false
var large = BitSet(limit: 4_000_000_000)        // up to 500 MB
large.add_all([3, 70_000_000])
large.last()                                    // 70000000
```

## RadixTree

Texts by how they start. `longest_prefix` finds the most precise rule for a text, `under` everything that starts with one.

```binx
var areas = RadixTree.of({"+1": "North America", "+1514": "Montreal", "+1418": "Quebec"})
areas.longest_prefix("+15145550100")            // Entry("+1514", "Montreal")
areas.longest_prefix("+16135550100")            // Entry("+1", "North America")
areas.under("+14")[0].key                       // "+1418"
areas.count_under("+1")                         // 3
areas.keys()                                    // ["+1", "+1418", "+1514"]
```

| | |
|---|---|
| `RadixTree.of(map)`, `to_map()` | |
| `len()`, `has(key)`, `get(key)`, `put(key, value)`, `change(key, missing, f)`, `remove(key)`, `clear()` | as in a Map |
| `longest_prefix(text)` | the longest key that `text` starts with |
| `prefixes(text)` | all the keys that it starts with, the shortest first |
| `under(prefix)`, `some_under(prefix, n)` | the entries whose keys start with it; at most `n`, for an autocomplete |
| `count_under(prefix)`, `remove_under(prefix)` | |
| `first()`, `last()`, `keys()`, `values()`, `entries()` | in the order of the bytes |

It compares bytes, so upper and lower case differ, and so do two ways of writing `é`: make them the same before putting them in.

## Slab

You leave a thing and get a number, as in a cloakroom. Finding it by its number takes one step, and the number of something that was removed never finds another thing.

```binx
var players: Slab[String] = Slab()
let ana = players.next_id()
players.add("Ana")
players.get(ana)                                // "Ana"
players.remove(ana)
players.add("Luc")
players.get(ana)                                // none
```

`next_id()` (what the next `add` gives), `add(item)`, `has(id)`, `get(id)`, `put(id, item)`, `change(id, f)`, `remove(id)`, `ids()`, `items()`, `len()`, `clear()`. Removing changes the order of the others.

It's for things that point to each other, which BinX's values can't do: a tree or a graph is a Slab of nodes that hold each other's ids.

## JSON

A structure goes out through the List or the Map it gives, and comes back from it:

| | Out | In |
|---|---|---|
| `SortedMap` | `json.encode(to_map(prices))` | `sorted(map)` |
| `SortedSet`, `Set`, `BitSet` | `json.encode(tags.items())` | `Set.of(list)` |
| `IndexedMap`, `MultiMap`, `TwoWayMap`, `RadixTree` | `json.encode(orders.to_map())` | `MultiMap.of(map)` |
| `Deque` | `json.encode(line.to_list())` | `Deque.of(list)` |

```binx
import collections.{sorted, to_map}
import json

let read: Map[String, Int] = json.decode('{"tea":275,"cookie":225}')?
json.encode(to_map(sorted(read)))               // {"cookie":225,"tea":275}
```

`sorted` makes a `SortedMap` from a Map, and `to_map` a Map in its order. They're functions of the module because a Map's keys are only `Int` or `String`; a sorted map with other keys goes out as its `entries()`.

## Compared with Go and Rust

| Go | Rust | Here |
|---|---|---|
| google/btree `BTreeG`, gods `treemap` | `BTreeMap` | `SortedMap`, which also gives the number of a key, `position` and `at` |
| gods `treeset` | `BTreeSet` | `SortedSet` |
| `AscendRange`, `DescendLessOrEqual` | `range(a..b).rev()` | `from(a).before(b).backwards()` |
| `ReplaceOrInsert`, `Delete`, `DeleteMin` | `insert`, `remove`, `pop_first` | `put`, `remove`, `first` and `remove_first` |
| `Clone` | `clone` (copies all) | `let copy = map` |
| gods `linkedhashmap` | `indexmap::IndexMap` | BinX's own `Map`, or `IndexedMap` |
| | `shift_remove`, `swap_remove`, `get_index`, `move_index` | `remove`, `swap_remove`, `at`, `insert_at` and `move_to_end` |
| | `entry(k).or_insert(0)` | `change(k, 0, f)` |
| gods `hashset` | `HashSet` | `Set` |
| gods `hashbidimap` | `bimap` | `TwoWayMap` |
| `container/list`, gammazero/deque | `VecDeque` | `Deque` |
| `container/ring` | | `RingBuffer` |
| `container/heap`: five functions to write | `BinaryHeap`, `Reverse` for the smallest | `Heap` |
| `heap.Fix` | `priority_queue`, petgraph's `MinScored` in a heap | `PriorityQueue` |
| bits-and-blooms/bitset | `fixedbitset`, `bitvec` | `BitSet` |
| hashicorp go-immutable-radix | `radix_trie` | `RadixTree` |
| | `slab`, `slotmap` | `Slab` |
| | `smallvec` | see below |

## Limits

- **Nothing takes out and gives back in one call**, as `pop` does: a method that changes a value can't have a result in BinX. Ask `first()`, then `remove_first()`.
- **No `[]` on them, and no `for`**: BinX keeps both for its own types. Use `get` and `at`, and `for e in map.entries()`.
- **No `smallvec`** (a list that keeps a few items without asking for memory): a package can't choose where BinX keeps a list.
- **No linked list**: a `Deque` does its work with less memory. **No red-black, AVL or skip-list map** beside `SortedMap`: they answer the same questions.
- **`BitSet` isn't compressed**, as Roaring bitmaps are: for a few numbers far apart, a `SortedSet` takes less.
- **No blocking or concurrent versions**: values aren't shared between processes in BinX. Give one process the structure, and talk to it through channels.
- **A copy, then a change**, copies the list of leaves of a `SortedMap` once (up to 2 ms for a million entries) and the leaf that changes; the other structures copy their lists once, as a List does. Go's `Clone` and `go-immutable-radix` share more.
- **An `order` must not change its mind**: with a rule that says that `a` goes before `b` and `b` before `a`, keys get lost. It can't crash.

## Speed

Nanoseconds for each entry, on an Apple M1 (macOS 27.4), beside the same work in Go 1.26 and Rust 1.100. The first number is with 1,000 entries, the second with 1,000,000, where most of the time goes to waiting for the memory. In **bold**, the quickest.

| | BinX | Go | Rust |
|---|---|---|---|
| **Sorted map**, numbers: insert | 125 / 289 | 78 / 257 | **40 / 161** |
| find | 56 / 262 | 62 / 274 | **23 / 175** |
| walk (`fold`) | 2.7 / 6.1 | 2.5 / **4.8** | **1.3** / 5.8 |
| remove | 111 / 284 | 75 / 274 | **34 / 177** |
| insert, keys in order | 42 / **50** | 41 / 87 | **36** / 62 |
| **Sorted map**, texts: insert | 297 / 981 | 124 / 580 | **103 / 505** |
| find | 237 / 1004 | 85 / 652 | **63 / 532** |
| walk (`fold`) | 4.4 / 23 | **2.9 / 6.4** | 4.1 / 16 |
| remove | 271 / 1030 | 110 / 649 | **93 / 509** |
| **IndexedMap**: insert | 35 / **46** | 74 / 130 | **31 / 46** |
| find | 17 / 36 | 9.5 / 38 | **7.2 / 24** |
| `swap_remove` | 38 / 60 | | **16 / 44** |
| `remove`, the others stay in order | 67 / 117 | | not run: `shift_remove` moves all |
| **Heap**: push all, then pop all | 101 / 162 | 119 / 266 | **14 / 66** |
| **PriorityQueue**: push, change, pop | 426 / 1575 | | **110 / 824** |
| **Deque**: push, then front to back | 30 / 31 | 11 / 11 | **2.7 / 3.7** |
| **BitSet**: add, then walk | 9.9 / 10 | 7.1 / 8.7 | **1.3 / 2.7** |
| **Slab**: add, get, remove | 43 / 46 | | **3.2 / 4.6** |
| **RadixTree**: insert | **379 / 1263** | 475 / 1664 | |
| find | 146 / 775 | **95 / 610** | |
| longest prefix | 192 / 924 | **94 / 576** | |

What a million entries take, number to number: a `SortedMap` 33 bytes for each (Go 25, Rust 27), an `IndexedMap` 57 (Go 62, Rust 63). A `RadixTree` with keys like `order-88172645463325252` takes 164, with the keys. For BinX that's what the program's memory grew by; Go and Rust count what they asked for.

So Rust is the quickest nearly everywhere, by 1.5 to 4 times on sorted maps and up to 13 times on the smallest steps, like those of a Slab or a Deque. Beside Go, numbers come out about even, and texts and the Deque take 2 to 3 times longer. Three things cost here: an answer that may be `none` asks for a little memory (about 9 ns), a method that changes something takes about 6 ns where Go writes it into the loop, and a text is held and let go around each comparison. Building with `--like-c`, which leaves the checks out, changes less than the noise.

What was compared: google/btree 1.1.3, gods 2.0.0-alpha, container/heap, gammazero/deque 1.2.6, bits-and-blooms/bitset 1.30.3, go-immutable-radix 2.1.0 (in one transaction); Rust's `BTreeMap`, `BinaryHeap` and `VecDeque`, indexmap 2, priority-queue 2, fixedbitset 0.5, slab 0.4. The keys are the same numbers at random in the three. `PriorityQueue` does more than Rust's: equals come out in the order they came in.

The numbers are the best of 3 short runs, on a computer that was doing other work (a load of 7 to 15). To run them:

```sh
binx run bench/collections_bench.bx
binx run bench/collections_bench.bx memory
cd bench/go && go run .
cd bench/rust && cargo run --release
```

## Tests

`./test.sh` runs them, with every line of the package required to run. Each structure goes through thousands of random changes, the same ones each time, beside a plain List or Map that does the same the slow way, and they must agree at every step; the trees are also checked inside. [cost_test.bx](tests/cost_test.bx) makes the same changes to 5,000 entries and to 300,000, and fails when the large one takes much longer: a sign that each change copies the rest.

`examples/montreal.bx` is a program with all of them:

```sh
cd examples
binx run montreal.bx
```

## License

[Apache License, Version 2.0](LICENSE).
