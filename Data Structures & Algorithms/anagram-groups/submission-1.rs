impl Solution {
    pub fn group_anagrams(strs: Vec<String>) -> Vec<Vec<String>> {
        let mut map: HashMap<[i32; 26], Vec<String>> = HashMap::new();

        for string in strs {
            let mut count = [0i32; 26];
            let con_string = string.to_lowercase();

            for c in con_string.bytes() {
                count[(c - b'a') as usize] += 1;
            }

            let list = map.entry(count).or_insert(Vec::new());
            list.push(string);
        }

        map.into_values().collect()
    }
}
