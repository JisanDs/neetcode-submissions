use std::collections::HashSet;

impl Solution {
    pub fn longest_consecutive(nums: Vec<i32>) -> i32 {
        let unique_num: HashSet<i32> = nums.iter().cloned().collect();

        let mut longest = 0;

        for n in nums {
            let num = n - 1;
            if !unique_num.contains(&num) {
                let mut length = 1;
                while unique_num.contains(&(n + length)) {
                    length += 1;
                }
                longest = longest.max(length);
            }
        }

        longest
    }
}
