class Solution {
public:
    bool canMakeSubsequence(string s, string t) {
        int n = s.size(), m = t.size();
        vector<int> suf(n+1, -1);
        suf[n] = m;
        for(int i=n-1; i>=0; i--) {
            int j = suf[i+1] - 1;
            if(j == 0) break;
            while(j >= 0 && t[j] != s[i]) j--;
            suf[i] = j;
        }

        int pre = 0;
        for(int i=0; i<n; i++) {
            if(pre < suf[i+1]) return true;
            while(pre < m && t[pre] != s[i]) pre++;
            if(pre == m) break;
            pre++;
        }
        return false;
    }
};