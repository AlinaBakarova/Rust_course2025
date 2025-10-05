pub fn longest_common_prefix(strs: Vec<&str>) -> String {
    if strs.is_empty() {
        return "".to_string();
    }
    let filter = &strs[0];
    let mut ans = filter.len();

    for s in &strs[1..] {
        ans = std::cmp::min(ans, s.len());
        if ans == 0 {
            break;
        }
        for ((i, char_s), char_filter) in s.char_indices().zip(filter.chars()) {
            if i == ans {
                break;
            }
            if char_s != char_filter {
                ans = i;
                break;
            }
        }
    }
    filter[0..ans].to_string()
}
