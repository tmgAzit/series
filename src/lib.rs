pub fn series(digits: &str, len: usize) -> Vec<String> {
    if len > digits.len() {
        return vec![];
    }
    let mut result = vec![];
    for i in 0..digits.len().saturating_sub(len - 1){
        result.push(digits[i..i + len].to_string());
    }
    result
}
