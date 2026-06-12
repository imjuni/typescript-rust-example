use napi_derive::napi;

#[napi]
pub fn sum(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sum() {
        assert_eq!(sum(3, 7), 10);
    }

    #[test]
    fn test_sum_negative() {
        assert_eq!(sum(-1, 1), 0);
    }
}