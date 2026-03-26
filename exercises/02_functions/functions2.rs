// TODO: Add the missing type of the argument `num` after the colon `:`.
fn call_me(num:i32) {
    for i in 0..num {
        println!("Ring! Call number {}", i + 1 );
    }
}

fn liftoff() {
    for number in (1..10).rev() {
        println!("{number}!");
    }
}

fn main() {
    call_me(5);
    liftoff();
}
