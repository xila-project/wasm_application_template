#[cfg(target_arch = "wasm32")]
fn main() {
    // Reference the Xila guest SDK so the dependency stays linked; replace the
    // greeting with calls into it. Erased at compile time, no runtime cost.
    use wasm as _;
    println!("Hello from your Xila WebAssembly app!");
}

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    println!("Build this app for wasm32-wasip1 to run it in Xila.");
}
