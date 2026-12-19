impl Solution {
    pub fn top_k_frequent(nums: Vec<i32>, k: i32) -> Vec<i32> {
        let k = (k as usize);

        let mut frq: HashMap<i32, usize> = HashMap::new();


        for num in nums {
            let count = frq.entry(num).or_insert(0);
            *count += 1;
        }

        let mut frq_vec: Vec<(i32, usize)> = frq.into_iter().collect();
        frq_vec.sort_unstable_by(|a, b| b.1.cmp(&a.1));

        frq_vec.into_iter().take(k).map(|(num, _)| num).collect()
    }
}
