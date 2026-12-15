impl Solution {
    pub fn is_anagram(s: String, t: String) -> bool {
        let mut s_chars: Vec<char> = s.chars().collect();
        let mut t_chars: Vec<char> = t.chars().collect();

        s_chars.sort();
        t_chars.sort();

        // let s_sorted: String = s_chars.into_iter().collect();
        // let t_sorted: String = t_chars.into_iter().collect();

        if s_chars == t_chars {
            true
        } else { 
            false
        }
    }
}
