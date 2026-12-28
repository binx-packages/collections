// The same work as ../collections_bench.bx, with Go's packages.
package main

import (
	"container/heap"
	"fmt"
	"runtime"
	"time"

	"github.com/bits-and-blooms/bitset"
	"github.com/emirpasic/gods/v2/maps/linkedhashmap"
	"github.com/gammazero/deque"
	"github.com/google/btree"
	iradix "github.com/hashicorp/go-immutable-radix/v2"
)

type entry[K any] struct {
	key   K
	value int64
}

func next(x int64) int64 {
	x ^= x << 13
	x ^= int64(uint64(x) >> 7)
	x ^= x << 17
	return x
}

func say(what string, n, rounds int, t time.Time) {
	fmt.Printf("%s\t%d\t%.1f\n", what, n, float64(time.Since(t).Nanoseconds())/float64(n*rounds))
}

func held() float64 {
	runtime.GC()
	var m runtime.MemStats
	runtime.ReadMemStats(&m)
	return float64(m.HeapAlloc)
}

var sink int64

func sorted[K int64 | string](what string, keys []K, rounds int) {
	n := len(keys)
	less := func(a, b entry[K]) bool { return a.key < b.key }
	before := held()
	trees := make([]*btree.BTreeG[entry[K]], rounds)
	t := time.Now()
	for r := range trees {
		trees[r] = btree.NewG(32, less)
		for i, k := range keys {
			trees[r].ReplaceOrInsert(entry[K]{k, int64(i)})
		}
	}
	say(what+" insert", n, rounds, t)
	if what == "sorted numbers" {
		fmt.Printf("%s bytes\t%d\t%.1f\n", what, n, (held()-before)/float64(n*rounds))
	}
	t = time.Now()
	for _, tree := range trees {
		for _, k := range keys {
			e, _ := tree.Get(entry[K]{key: k})
			sink += e.value
		}
	}
	say(what+" find", n, rounds, t)
	t = time.Now()
	for _, tree := range trees {
		tree.Ascend(func(e entry[K]) bool { sink += e.value; return true })
	}
	say(what+" walk", n, rounds, t)
	t = time.Now()
	for _, tree := range trees {
		for _, k := range keys {
			tree.Delete(entry[K]{key: k})
		}
	}
	say(what+" remove", n, rounds, t)
}

type smallest []int64

func (h smallest) Len() int           { return len(h) }
func (h smallest) Less(i, j int) bool { return h[i] < h[j] }
func (h smallest) Swap(i, j int)      { h[i], h[j] = h[j], h[i] }
func (h *smallest) Push(x any)        { *h = append(*h, x.(int64)) }
func (h *smallest) Pop() any {
	old := *h
	x := old[len(old)-1]
	*h = old[:len(old)-1]
	return x
}

func main() {
	for _, c := range [][2]int{{1000, 200}, {1000000, 1}} {
		n, rounds := c[0], c[1]
		keys := make([]int64, n)
		texts := make([]string, n)
		x := int64(88172645463325252)
		for i := range keys {
			x = next(x)
			keys[i] = x
			texts[i] = fmt.Sprintf("order-%d", x)
		}
		sorted("sorted numbers", keys, rounds)
		sorted("sorted texts", texts, rounds)

		t := time.Now()
		for r := 0; r < rounds; r++ {
			tree := btree.NewG(32, func(a, b entry[int64]) bool { return a.key < b.key })
			for i := int64(0); i < int64(n); i++ {
				tree.ReplaceOrInsert(entry[int64]{i, i})
			}
		}
		say("sorted in order", n, rounds, t)

		before := held()
		maps := make([]*linkedhashmap.Map[int64, int64], rounds)
		t = time.Now()
		for r := range maps {
			maps[r] = linkedhashmap.New[int64, int64]()
			for i, k := range keys {
				maps[r].Put(k, int64(i))
			}
		}
		say("indexed insert", n, rounds, t)
		fmt.Printf("indexed bytes\t%d\t%.1f\n", n, (held()-before)/float64(n*rounds))
		t = time.Now()
		for _, m := range maps {
			for _, k := range keys {
				v, _ := m.Get(k)
				sink += v
			}
		}
		say("indexed find", n, rounds, t)

		t = time.Now()
		for r := 0; r < rounds; r++ {
			h := &smallest{}
			for _, k := range keys {
				heap.Push(h, k)
			}
			for h.Len() > 0 {
				sink ^= heap.Pop(h).(int64)
			}
		}
		say("heap push and pop", n, rounds, t)

		t = time.Now()
		for r := 0; r < rounds; r++ {
			var q deque.Deque[int64]
			for _, k := range keys {
				q.PushBack(k)
			}
			for i := 0; i < n; i++ {
				k := q.PopFront()
				sink ^= k
				q.PushBack(k)
			}
		}
		say("deque push, and move from front to back", n, rounds, t)

		t = time.Now()
		for r := 0; r < rounds; r++ {
			b := bitset.New(uint(n * 8))
			for _, k := range keys {
				b.Set(uint(uint64(k)>>1) % uint(n*8))
			}
			for i, ok := b.NextSet(0); ok; i, ok = b.NextSet(i + 1) {
				sink ^= int64(i)
			}
			sink += int64(b.Count())
		}
		say("bits add and walk", n, rounds, t)

		trees := make([]*iradix.Tree[int64], rounds)
		t = time.Now()
		for r := range trees {
			txn := iradix.New[int64]().Txn()
			for i, k := range texts {
				txn.Insert([]byte(k), int64(i))
			}
			trees[r] = txn.Commit()
		}
		say("radix insert", n, rounds, t)
		t = time.Now()
		for _, tree := range trees {
			for _, k := range texts {
				v, _ := tree.Get([]byte(k))
				sink += v
			}
		}
		say("radix find", n, rounds, t)
		t = time.Now()
		for _, tree := range trees {
			for _, k := range texts {
				_, v, _ := tree.Root().LongestPrefix([]byte(k))
				sink += v
			}
		}
		say("radix longest prefix", n, rounds, t)
	}
}
