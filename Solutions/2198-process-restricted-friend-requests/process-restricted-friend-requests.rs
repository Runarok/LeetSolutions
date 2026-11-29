
impl Solution {
    pub fn friend_requests(
        n: i32,
        restrictions: Vec<Vec<i32>>,
        requests: Vec<Vec<i32>>,
    ) -> Vec<bool> {

        let n = n as usize;
        let mut parent: Vec<usize> = (0..n).collect();
        let mut result = Vec::new();

        fn find(parent: &mut Vec<usize>, x: usize) -> usize {
            if parent[x] != x {
                parent[x] = find(parent, parent[x]);
            }
            parent[x]
        }

        for req in requests {
            let u = req[0] as usize;
            let v = req[1] as usize;

            let ru = find(&mut parent, u);
            let rv = find(&mut parent, v);

            if ru == rv {
                result.push(true);
                continue;
            }

            let mut valid = true;

            for r in &restrictions {
                let x = find(&mut parent, r[0] as usize);
                let y = find(&mut parent, r[1] as usize);

                if (x == ru && y == rv) ||
                   (x == rv && y == ru) {
                    valid = false;
                    break;
                }
            }

            if valid {
                parent[ru] = rv;
                result.push(true);
            } else {
                result.push(false);
            }
        }

        result
    }
}
