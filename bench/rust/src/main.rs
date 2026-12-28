// The same work as ../collections_bench.bx, with Rust's collections and the crates people use.
use fixedbitset::FixedBitSet;
use indexmap::IndexMap;
use priority_queue::PriorityQueue;
use slab::Slab;
use std::alloc::{GlobalAlloc, Layout, System};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap, VecDeque};
use std::hint::black_box;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::time::Instant;

struct Counted;
static HELD: AtomicUsize = AtomicUsize::new(0);
unsafe impl GlobalAlloc for Counted {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        HELD.fetch_add(l.size(), Relaxed);
        System.alloc(l)
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        HELD.fetch_sub(l.size(), Relaxed);
        System.dealloc(p, l)
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        HELD.fetch_add(n, Relaxed);
        HELD.fetch_sub(l.size(), Relaxed);
        System.realloc(p, l, n)
    }
}
#[global_allocator]
static A: Counted = Counted;

struct Random(i64);
impl Random {
    fn next(&mut self) -> i64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= ((x as u64) >> 7) as i64;
        x ^= x << 17;
        self.0 = x;
        x
    }
}

fn say(what: &str, n: usize, rounds: usize, t: Instant) {
    println!("{what}\t{n}\t{:.1}", t.elapsed().as_nanos() as f64 / (n * rounds) as f64);
}

fn numbers(n: usize) -> Vec<i64> {
    let mut r = Random(88172645463325252);
    (0..n).map(|_| r.next()).collect()
}

fn texts(n: usize) -> Vec<String> {
    numbers(n).iter().map(|x| format!("order-{x}")).collect()
}

fn sorted<K: Ord + Clone>(what: &str, keys: &[K], rounds: usize) {
    let n = keys.len();
    let held = HELD.load(Relaxed);
    let mut maps: Vec<BTreeMap<K, i64>> = (0..rounds).map(|_| BTreeMap::new()).collect();
    let t = Instant::now();
    for m in maps.iter_mut() {
        for (i, k) in keys.iter().enumerate() {
            m.insert(k.clone(), i as i64);
        }
    }
    say(&format!("{what} insert"), n, rounds, t);
    if what == "sorted numbers" {
        println!("{what} bytes\t{n}\t{:.1}", (HELD.load(Relaxed) - held) as f64 / (n * rounds) as f64);
    }
    let t = Instant::now();
    let mut sum = 0;
    for m in &maps {
        for k in keys {
            sum += m.get(k).unwrap();
        }
    }
    say(&format!("{what} find"), n, rounds, t);
    let t = Instant::now();
    for m in &maps {
        sum += m.values().sum::<i64>();
    }
    say(&format!("{what} walk"), n, rounds, t);
    let t = Instant::now();
    for m in maps.iter_mut() {
        for k in keys {
            m.remove(k);
        }
    }
    say(&format!("{what} remove"), n, rounds, t);
    black_box(sum);
}

fn main() {
    for (n, rounds) in [(1_000usize, 200usize), (1_000_000, 1)] {
        let keys = numbers(n);
        sorted("sorted numbers", &keys, rounds);
        sorted("sorted texts", &texts(n), rounds);

        let t = Instant::now();
        for _ in 0..rounds {
            let mut m = BTreeMap::new();
            for i in 0..n as i64 {
                m.insert(i, i);
            }
            black_box(m.len());
        }
        say("sorted in order", n, rounds, t);

        let held = HELD.load(Relaxed);
        let mut maps: Vec<IndexMap<i64, i64>> = (0..rounds).map(|_| IndexMap::new()).collect();
        let t = Instant::now();
        for m in maps.iter_mut() {
            for (i, k) in keys.iter().enumerate() {
                m.insert(*k, i as i64);
            }
        }
        say("indexed insert", n, rounds, t);
        println!("indexed bytes\t{n}\t{:.1}", (HELD.load(Relaxed) - held) as f64 / (n * rounds) as f64);
        let t = Instant::now();
        let mut sum = 0;
        for m in &maps {
            for k in &keys {
                sum += m.get(k).unwrap();
            }
        }
        say("indexed find", n, rounds, t);
        let t = Instant::now();
        for m in maps.iter_mut() {
            for k in &keys {
                m.swap_remove(k);
            }
        }
        say("indexed remove, swapping", n, rounds, t);

        let t = Instant::now();
        for _ in 0..rounds {
            let mut h = BinaryHeap::new();
            for k in &keys {
                h.push(Reverse(*k));
            }
            while let Some(Reverse(k)) = h.pop() {
                sum ^= k;
            }
        }
        say("heap push and pop", n, rounds, t);

        let t = Instant::now();
        for _ in 0..rounds {
            let mut q = PriorityQueue::new();
            for k in &keys {
                q.push(*k, Reverse(*k >> 8));
            }
            for k in &keys {
                q.change_priority(k, Reverse(*k >> 9));
            }
            while let Some((k, _)) = q.pop() {
                sum ^= k;
            }
        }
        say("priority queue push, change and pop", n, rounds, t);

        let t = Instant::now();
        for _ in 0..rounds {
            let mut q = VecDeque::new();
            for k in &keys {
                q.push_back(*k);
            }
            for _ in 0..n {
                let k = q.pop_front().unwrap();
                sum ^= k;
                q.push_back(k);
            }
        }
        say("deque push, and move from front to back", n, rounds, t);

        let t = Instant::now();
        for _ in 0..rounds {
            let mut b = FixedBitSet::with_capacity(n * 8);
            for k in &keys {
                b.insert((*k as u64 >> 1) as usize % (n * 8));
            }
            for i in b.ones() {
                sum ^= i as i64;
            }
            sum += b.count_ones(..) as i64;
        }
        say("bits add and walk", n, rounds, t);

        let t = Instant::now();
        for _ in 0..rounds {
            let mut s = Slab::new();
            let ids: Vec<usize> = keys.iter().map(|k| s.insert(*k)).collect();
            for id in ids {
                sum ^= s.remove(id);
            }
        }
        say("slab add and remove", n, rounds, t);
        black_box(sum);
    }
}
