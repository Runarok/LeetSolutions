class Solution {
    func minLights(_ lights: [Int]) -> Int {
        let n = lights.count
        var diff = [Int](repeating: 0, count: n + 1)

        for i in 0..<n {
            let v = lights[i]

            if v > 0 {
                diff[max(0, i - v)] += 1
                diff[min(n, i + v + 1)] -= 1
            }
        }

        diff[n] += 1

        var isLit = 0
        var len = 0
        var ans = 0

        for i in 0...n {
            isLit += diff[i]

            if isLit > 0 {
                ans += (len + 2) / 3
                len = 0
            } else {
                len += 1
            }
        }

        return ans
    }
}