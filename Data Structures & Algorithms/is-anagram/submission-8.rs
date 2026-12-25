impl Solution {
    pub fn is_anagram(s: String, t: String) -> bool {
        if s.len() != t.len() {
            return false;
        }

        let mut map = [0i32; 26];

        for (a, b) in s.bytes().zip(t.bytes()) {
            map[(a - b'a') as usize] += 1;
            map[(b - b'a') as usize] -= 1;
        }

        map.iter().all(|&x| x == 0)
    }
}
