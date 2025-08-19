# Bubble and Radix Sort

This repo contains implementations of Bubble Sort for slices of u8, u16, and i16 and Redix Sort for slices of u32 and i32.

It is possible to implement Radix Sort for f32, but I haven't done it yet.

This repo was inspired by this video: [https://www.youtube.com/watch?v=Y95a-8oNqps](https://www.youtube.com/watch?v=Y95a-8oNqps)

# Usage

Add this repo as one of your cargo dependencies. Then use as follows.

```rust
use sorting::{BucketSort, RadixSort};

fn main() {
    let a = [300000, 200000, 100000];
    println!("{:?}", a.radix_sort());

    let b: [u8; 3] = [3, 2, 1];
    println!("{:?}", b.bucket_sort());
}
```

```rust
use sorting::{BucketSort, RadixSort};

let a = [300000, 200000, 100000];
assert_eq!(a.radix_sort(), [100000, 200000, 300000]);

let b: [u8; 3] = [3, 2, 1];
assert_eq!(b.bucket_sort(), [1, 2, 3]);
```

# Tests

`cargo run test`

# Documentation

`cargo doc --open`
