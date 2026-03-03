# `#[async_bounds()]`

This repo is a Rust crate providing an attribute proc-macro that allows
declaring explicit trait and lifetime bounds on the `Future` returned
from an `async fn`.

## Example
```rust
use async_bounds::async_bounds;

trait MyAsyncTrait {
    #[async_bounds(Send + '_)]
    async fn func(&self) -> i32;
}
```

The attribute expands the above to:
```rust
trait MyAsyncTrait {
    fn func(&self) -> impl Future<Output = i32> + Send + '_;
}
```
