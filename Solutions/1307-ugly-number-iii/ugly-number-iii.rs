
impl Solution {
    pub fn nth_ugly_number(n: i32, a: i32, b: i32, c: i32) -> i32 {

        // Convert everything to i64 to prevent integer overflow
        // while calculating LCM and multiplication.
        let n = n as i64;
        let a = a as i64;
        let b = b as i64;
        let c = c as i64;

        // Helper function to calculate GCD using Euclidean Algorithm.
        fn gcd(x: i64, y: i64) -> i64 {
            if y == 0 {
                return x;
            }

            gcd(y, x % y)
        }

        // Helper function to calculate LCM.
        //
        // Formula:
        // LCM(a, b) = (a / GCD(a, b)) * b
        //
        // Divide first to reduce the possibility of overflow.
        fn lcm(x: i64, y: i64) -> i64 {
            (x / gcd(x, y)) * y
        }

        // Calculate the LCM of every pair.
        //
        // These are needed to avoid counting numbers
        // divisible by multiple values more than once.
        let ab = lcm(a, b);
        let bc = lcm(b, c);
        let ac = lcm(a, c);

        // Calculate the LCM of all three numbers.
        let abc = lcm(ab, c);

        // Count how many positive integers <= mid
        // are divisible by a OR b OR c.
        //
        // We use the Inclusion-Exclusion Principle:
        //
        // Count(a OR b OR c) =
        //
        // Count(a) + Count(b) + Count(c)
        // - Count(a AND b)
        // - Count(b AND c)
        // - Count(a AND c)
        // + Count(a AND b AND c)
        //
        // A number divisible by both a and b, for example,
        // is divisible by LCM(a, b).
        let count = |mid: i64| -> i64 {

            mid / a
            + mid / b
            + mid / c

            - mid / ab
            - mid / bc
            - mid / ac

            + mid / abc
        };

        // Binary search for the nth ugly number.
        //
        // We know the answer is guaranteed to be
        // between 1 and 2 * 10^9.
        let mut left: i64 = 1;
        let mut right: i64 = 2_000_000_000;

        // Find the smallest number whose ugly-number count
        // is greater than or equal to n.
        while left < right {

            // Calculate middle without risking overflow.
            let mid = left + (right - left) / 2;

            // Count ugly numbers up to mid.
            let ugly_count = count(mid);

            if ugly_count >= n {

                // There are at least n ugly numbers
                // up to mid.
                //
                // So the answer could be mid itself
                // or somewhere to its left.
                right = mid;

            } else {

                // There are fewer than n ugly numbers
                // up to mid.
                //
                // Therefore, the answer must be
                // strictly greater than mid.
                left = mid + 1;
            }
        }

        // left == right, which is the smallest number
        // containing at least n ugly numbers.
        left as i32
    }
}
