
impl Solution {
    pub fn smallest_string_with_swaps(
        s: String,
        pairs: Vec<Vec<i32>>
    ) -> String {

        // Convert the input string into a vector of characters.
        // This allows us to modify characters at specific indices.
        let mut chars: Vec<char> = s.chars().collect();

        // Number of characters in the string.
        let n = chars.len();

        // ---------------------------------------------
        // STEP 1: Initialize the Disjoint Set Union
        // ---------------------------------------------

        // Initially, every index is its own parent.
        //
        // Example:
        // parent = [0, 1, 2, 3]
        //
        // This means:
        // 0 is connected to itself.
        // 1 is connected to itself.
        // And so on.
        let mut parent: Vec<usize> = (0..n).collect();

        // Rank helps keep the DSU tree relatively balanced.
        // It represents an approximate height of each tree.
        let mut rank = vec![0; n];

        // ---------------------------------------------
        // STEP 2: Find operation with Path Compression
        // ---------------------------------------------

        // Find the root representative of an index.
        //
        // If two indices have the same root,
        // they belong to the same connected component.
        fn find(parent: &mut Vec<usize>, x: usize) -> usize {

            // If x is its own parent, it is the root.
            if parent[x] != x {
                // Path compression:
                // Directly connect x to its root.
                parent[x] = find(parent, parent[x]);
            }

            parent[x]
        }

        // ---------------------------------------------
        // STEP 3: Union operation
        // ---------------------------------------------

        // Connect two indices into the same component.
        fn union(
            parent: &mut Vec<usize>,
            rank: &mut Vec<usize>,
            a: usize,
            b: usize
        ) {

            // Find the root of both indices.
            let root_a = find(parent, a);
            let root_b = find(parent, b);

            // Already in the same component.
            // Nothing needs to be done.
            if root_a == root_b {
                return;
            }

            // Union by rank:
            // Attach the shorter tree under the taller tree.
            if rank[root_a] < rank[root_b] {

                parent[root_a] = root_b;

            } else if rank[root_a] > rank[root_b] {

                parent[root_b] = root_a;

            } else {

                // Both trees have equal rank.
                // Attach one tree under the other.
                parent[root_b] = root_a;

                // Increase the rank of the new root.
                rank[root_a] += 1;
            }
        }

        // ---------------------------------------------
        // STEP 4: Process all the swap pairs
        // ---------------------------------------------

        // Every pair indicates that its two indices
        // can swap characters.
        //
        // By joining these indices, we build connected
        // components representing all possible swaps.
        for pair in pairs {

            let a = pair[0] as usize;
            let b = pair[1] as usize;

            union(&mut parent, &mut rank, a, b);
        }

        // ---------------------------------------------
        // STEP 5: Group indices by their components
        // ---------------------------------------------

        // HashMap:
        // Key   = component root
        // Value = characters belonging to that component
        //
        // Example:
        // s = "dcab"
        // pairs = [[0,3], [1,2]]
        //
        // Components:
        // Component 1 -> indices [0, 3], characters ['d', 'b']
        // Component 2 -> indices [1, 2], characters ['c', 'a']
        use std::collections::HashMap;

        let mut groups: HashMap<usize, Vec<char>> = HashMap::new();

        // Visit every index and group its character
        // according to its component root.
        for i in 0..n {

            let root = find(&mut parent, i);

            // Add the character to its component.
            groups.entry(root)
                  .or_insert(Vec::new())
                  .push(chars[i]);
        }

        // ---------------------------------------------
        // STEP 6: Sort characters in every component
        // ---------------------------------------------

        // We can freely rearrange characters within
        // the same connected component.
        //
        // Therefore, sorting the characters gives us
        // the smallest possible arrangement.
        for group in groups.values_mut() {

            // Sort characters alphabetically.
            group.sort_unstable();
        }

        // ---------------------------------------------
        // STEP 7: Rebuild the lexicographically smallest string
        // ---------------------------------------------

        // Keep track of how many characters we have
        // already taken from each component.
        //
        // Since each component's characters are sorted,
        // we always take the smallest remaining character.
        let mut positions: HashMap<usize, usize> = HashMap::new();

        // Visit indices from left to right.
        for i in 0..n {

            // Find which component this index belongs to.
            let root = find(&mut parent, i);

            // Get the next unused character position
            // for this component.
            let pos = positions.entry(root).or_insert(0);

            // Take the smallest remaining character.
            chars[i] = groups[&root][*pos];

            // Move to the next character in this component.
            *pos += 1;
        }

        // ---------------------------------------------
        // STEP 8: Convert the character vector back to String
        // ---------------------------------------------

        chars.into_iter().collect()
    }
}
