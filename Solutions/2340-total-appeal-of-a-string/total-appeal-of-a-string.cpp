
class Solution {
public:
    long long appealSum(string s) {

        // Get the length of the given string
        int n = s.length();

        // Store the last occurrence index of each character.
        // Initially, every character has appeared at index -1.
        //
        // Example:
        // If 'a' was last seen at index 2,
        // last['a'] = 2
        //
        // We use -1 because no character has appeared yet.
        vector<int> last(26, -1);

        // This stores the total appeal of all substrings
        // ending at the current index.
        long long curr = 0;

        // This stores the final answer:
        // Sum of appeals of ALL possible substrings.
        long long ans = 0;

        // Traverse every character of the string
        for (int i = 0; i < n; i++) {

            // Convert the current character into an index
            // 'a' -> 0, 'b' -> 1, ..., 'z' -> 25
            int ch = s[i] - 'a';

            // Calculate how many new substrings ending at i
            // contain this character as a NEW distinct character.
            //
            // last[ch] tells us the previous occurrence.
            //
            // Number of substrings where this character
            // appears for the first time:
            //
            // i - last[ch]
            //
            // These substrings start from:
            // last[ch] + 1, last[ch] + 2, ..., i
            //
            // Each of these substrings gains an appeal of 1.
            int contribution = i - last[ch];

            // Update the appeal of all substrings
            // ending at the current index.
            //
            // Previous substrings' appeal is represented by curr.
            // Add the new contribution of the current character.
            curr += contribution;

            // Add the appeal of all substrings ending at i
            // to our final answer.
            ans += curr;

            // Update the last occurrence of this character
            // to the current index.
            last[ch] = i;
        }

        // Return the sum of appeals of all substrings
        return ans;
    }
};
