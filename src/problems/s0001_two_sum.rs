use crate::solution::Solution;
use std::collections::HashMap;

/// https://leetcode.com/problems/two-sum/
impl Solution {
    pub fn two_sum(nums: Vec<i32>, target: i32) -> Vec<i32> {
        let mut numbers_with_pairs: HashMap<i32, i32> = HashMap::new();

        for (i, &num) in nums.iter().enumerate() {
            let pair = target - num;

            if let Some(&index) = numbers_with_pairs.get(&num) {
                return vec![index, i as i32];
            }

            numbers_with_pairs.insert(pair, i as i32);
        }

        vec![]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Input {
        nums: Vec<i32>,
        target: i32,
    }

    struct TestCase<I, E> {
        input: I,
        expected: E,
    }

    #[test]
    fn test_two_sum() {
        let cases = vec![
            TestCase {
                input: Input {
                    nums: vec![2, 7, 11, 15],
                    target: 9,
                },
                expected: vec![0, 1],
            },
            TestCase {
                input: Input {
                    nums: vec![3, 2, 4],
                    target: 6,
                },
                expected: vec![1, 2],
            },
            TestCase {
                input: Input {
                    nums: vec![3, 3],
                    target: 6,
                },
                expected: vec![0, 1],
            },
        ];

        for case in cases {
            let solution = Solution::two_sum(case.input.nums, case.input.target);
            assert_eq!(case.expected, solution);
        }
    }
}