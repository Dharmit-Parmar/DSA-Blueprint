impl Solution {
    pub fn min_insertions(s: String) -> i32 {
        let mut insertions = 0;
        let mut right_needed = 0;  
        for b in s.bytes() {
            if b == b'(' {
                 
                if right_needed % 2 != 0 {
                    insertions += 1;
                    right_needed -= 1;
                }
                right_needed += 2;
            } else {
                
                right_needed -= 1;
                 
                if right_needed < 0 {
                    insertions += 1;
                    right_needed = 1;  
                }
            }
        }

        insertions + right_needed
    }
}
