use sorting::{BucketSort, RadixSort};

fn main() {
    let a = [300000, 200000, 100000];
    println!("{:?}", a.radix_sort());

    let b: [u8; 3] = [3, 2, 1];
    println!("{:?}", b.bucket_sort());
}
