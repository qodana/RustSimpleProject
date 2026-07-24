pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

pub fn problematic_code() -> String {
    let s = String::from("hello");
    let len = s.len();
    s.clone() + &s // Inefficient: cloning before borrowing
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}
