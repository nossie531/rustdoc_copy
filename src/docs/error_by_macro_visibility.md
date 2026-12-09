Error by macro visibility.

Documentation item is macro ('!' suffix).

So, their visibility rule is slightly different from that of regular items.

# Examples

Compilation of following code will success.

```rust
pub mod my_mod {
    use rustdoc_copy::prelude::*;

    /// This is my function.
    #[doc_share(doc)]
    pub fn my_func() {
        println!("`my_func` is called.");
    }
}

use my_mod::doc;

#[doc = doc::all!()]
pub fn my_func_alias() {
    my_mod::my_func();
}
```

Compilation of following code cause error.

```rust, compile_fail
pub mod my_mod {
    use rustdoc_copy::prelude::*;

    /// This is my function.
    #[doc_share(doc)]
    pub fn my_func() {
        println!("`my_func` is called.");
    }
}

// use my_mod::doc; // <---- 🚧 Shorthand path is not used.

#[doc = my_mod::doc::all!()] // <---- ❌ Error at `my_mod::doc::all!`.
pub fn my_func_alias() {
    my_mod::my_func();
}
```
