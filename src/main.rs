#[cfg(target_arch = "wasm32")]
fn main() {
    // Mark the Xila guest SDK as used until the application calls into it.
    // Cargo 1.100 warns about unused dependencies. This line adds no code.
    use wasm as _;
    println!("Hello from your Xila WebAssembly app!");
}

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    println!("Build this app for wasm32-wasip1 to run it in Xila.");
}
