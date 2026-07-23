pub fn collatz(n: u64) -> Option<u64> {
    let mut n = n;
    let mut counter = 0;
    while 1 < n {
        if n % 2 == 0 {
            n /= 2;
        }
        else {
            n *= 3;
            n += 1;
        }
        counter += 1;
    } 
    if n == 1 {
        return Option::Some(counter);
    }
    Option::None
}
