pub fn brackets_are_balanced(string: &str) -> bool {
    let mut stack = Vec::new();
    for el in string.chars() {
        match el {
            '{'| '['| '(' => stack.push(el),
            '}' => {
                if stack.pop() != Some('{') {
                    return false;
                }

            },
            ')' => {
                if stack.pop() != Some('(') {
                    return false;
                }

            },
            ']' => {
                if stack.pop() != Some('[') {
                    return false;
                }
            },
            _ =>{},
        }
    }
    stack.is_empty()
}
