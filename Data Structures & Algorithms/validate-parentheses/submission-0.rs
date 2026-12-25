impl Solution {
    pub fn is_valid(s: String) -> bool {
        let len = s.len();

        if len < 2 {
            return false;
        }

        let mut stack: Vec<char> = Vec::with_capacity(len);

        for ch in s.chars() {
            match ch {
                '{' => stack.push('}'),
                '[' => stack.push(']'),
                '(' => stack.push(')'),
                '}' | ']' | ')' => {
                    if stack.pop() != Some(ch) {
                        return false;
                    }
                }
                _ => return true,
            }
        }

        stack.is_empty()
    }
}
