pub fn common_rs() {
    // variable
    let a = "hello";
    println!("{a}");
    // shadowing
    let mut a = "world";
    println!("{a}");
    // mutable
    a = "temporaries";
    println!("{a}");
    // const, const globals cannot be mutable
    const SUBS : u32 = 100_000;
    println!("{SUBS}");
}