#![crate_name = "sorting"]
#![doc = include_str!("../README.md")]

pub trait BucketSort<T> {
    /// Sort a list of items using a bucket sort.
    /// This should sort the results in O(n + d) time,
    /// where n is the number of items to sort and d
    /// is 65526.
    fn bucket_sort(&self) -> Vec<T>;
}

pub trait RadixSort<T> {
    /// Sort a list of items using a two step bucket sort (radix sort).
    /// This should sort the results in 2*O(n + d) time,
    /// where n is the number of items to sort and d
    /// is 65526.
    fn radix_sort(&self) -> Vec<T>;
}

impl BucketSort<u8> for [u8] {
    fn bucket_sort(&self) -> Vec<u8> {
        let mut buckets = [0; u8::MAX as usize];
        let mut sorted = vec![];

        for item in self {
            buckets[*item as usize] += 1;
        }

        for (index, item) in buckets.iter().enumerate() {
            for _count in 0..*item {
                sorted.push(index as u8);
            }
        }

        sorted
    }
}

impl BucketSort<u16> for [u16] {
    fn bucket_sort(&self) -> Vec<u16> {
        let mut buckets = [0; u16::MAX as usize];
        let mut sorted = vec![];

        for item in self {
            buckets[*item as usize] += 1;
        }

        for (index, item) in buckets.iter().enumerate() {
            for _count in 0..*item {
                sorted.push(index as u16);
            }
        }

        sorted
    }
}

impl BucketSort<i16> for [i16] {
    fn bucket_sort(&self) -> Vec<i16> {
        let mut buckets = [0; i16::MAX as usize];
        let mut sorted = vec![];

        for item in self {
            buckets[*item as usize] += 1;
        }

        for (index, item) in buckets.iter().enumerate() {
            for _count in 0..*item {
                sorted.push(index as i16);
            }
        }

        sorted
    }
}

impl RadixSort<u32> for [u32] {
    fn radix_sort(&self) -> Vec<u32> {
        let mut lower: Vec<Vec<u32>> = vec![];
        let mut higher: Vec<Vec<u32>> = vec![];

        let mut sorted = vec![];

        for _ in 0..=u16::MAX {
            lower.push(vec![]);
            higher.push(vec![]);
        }

        for item in self {
            let low = (item & 0xFFFF) as usize;
            lower[low].push(*item);
        }

        for set in lower {
            for item in set {
                // let low = item as u16;
                let high = (item >> 16) as u16;
                higher[high as usize].push(item);
            }
        }

        for set in higher {
            for item in set {
                sorted.push(item);
            }
        }

        sorted
    }
}

impl RadixSort<i32> for [i32] {
    fn radix_sort(&self) -> Vec<i32> {
        let mut lower: Vec<Vec<i32>> = vec![];
        let mut higher: Vec<Vec<i32>> = vec![];

        let mut sorted = vec![];

        for _ in 0..=u16::MAX {
            lower.push(vec![]);
            higher.push(vec![]);
        }

        for item in self {
            let low = (item & 0xFFFF) as usize;
            lower[low].push(*item);
        }

        for set in lower {
            for item in set {
                // let low = item as u16;
                let high = (item >> 16) as u16;
                higher[high as usize].push(item);
            }
        }

        for set in higher {
            for item in set {
                sorted.push(item);
            }
        }

        sorted
    }
}

mod test {

    #[test]
    fn test_bucket_sort() {
        use crate::BucketSort;
        let sorted: Vec<u8> = vec![0, 1, 1, 3, 4, 5, 5, 5, 7, 8, 9, 100, 100, 101];
        let mixed: Vec<u8> = vec![9, 4, 1, 8, 5, 5, 3, 5, 7, 1, 0, 100, 101, 100];

        let sorted16: Vec<u16> = vec![0, 1, 1, 3, 4, 5, 5, 5, 7, 8, 9, 100, 100, 101];
        let mixed16: Vec<u16> = vec![9, 4, 1, 8, 5, 5, 3, 5, 7, 1, 0, 100, 101, 100];

        assert_eq!(sorted.bucket_sort(), sorted);
        assert_eq!(mixed.bucket_sort(), sorted);

        assert_eq!(sorted16.bucket_sort(), sorted16);
        assert_eq!(mixed16.bucket_sort(), sorted16);

        let t: [i16; 3] = [3, 2, 1];
        assert_eq!(t.bucket_sort(), [1, 2, 3]);
    }

    #[test]
    fn test_radix_sort_u32() {
        use crate::RadixSort;
        let sorted: Vec<u32> = vec![0, 1, 1, 3, 4, 5, 5, 5, 7, 8, 9, 100, 100, 101];
        let mixed: Vec<u32> = vec![9, 4, 1, 8, 5, 5, 3, 5, 7, 1, 0, 100, 101, 100];

        assert_eq!(sorted.radix_sort(), sorted);
        assert_eq!(mixed.radix_sort(), sorted);

        let mut flist = vec![];
        let mut blist = vec![];
        let test_size = 1000000;
        for n in 0..=test_size {
            flist.push(n);
            blist.push(test_size - n);
        }

        assert_eq!(flist[flist.len() - 1], blist[0]);
        assert_eq!(flist[0], blist[blist.len() - 1]);
        assert_eq!(blist.radix_sort(), flist);
    }

    #[test]
    fn test_radix_sort_i32() {
        use crate::RadixSort;
        let mut flist = vec![];
        let mut blist = vec![];
        let test_size_min = i32::MAX - 10000000;
        let test_size_max = i32::MAX;

        for n in test_size_min..=test_size_max {
            flist.push(n);
        }

        for n in (test_size_min..=test_size_max).rev() {
            blist.push(n);
        }

        assert_eq!(flist[flist.len() - 1], blist[0]);
        assert_eq!(flist[0], blist[blist.len() - 1]);
        assert_eq!(blist.radix_sort(), flist);
    }
}
