//! 1. Install `cargo-expand`, via `cargo install cargo-expand --locked`
//! 2. Run `cargo expand --example example` to see the resulting signatures

#![allow(dead_code)]

use async_bounds::async_bounds;

fn main() {}

#[async_bounds]
async fn example1() {}

#[async_bounds(Send)]
async fn example2() {}

#[async_bounds]
async fn example3() -> i32 {
    42
}

#[async_bounds(Send)]
async fn example4() -> i32 {
    42
}

trait Example {
    #[async_bounds]
    async fn non_send_no_return(&self);

    #[async_bounds(Send)]
    async fn send_no_return(&self);

    #[async_bounds]
    async fn non_send(&self) -> i32;

    #[async_bounds(Send)]
    async fn send(&self) -> i32;

    #[async_bounds]
    async fn non_send_no_return_default(&self) {}

    #[async_bounds(Send)]
    async fn send_no_return_default(&self) {}

    #[async_bounds]
    async fn non_send_default(&self) -> i32 {
        42
    }

    #[async_bounds(Send)]
    async fn send_default(&self) -> i32 {
        42
    }
}

impl Example for () {
    #[async_bounds]
    async fn non_send_no_return(&self) {}

    #[async_bounds(Send)]
    async fn send_no_return(&self) {}

    #[async_bounds]
    async fn non_send(&self) -> i32 {
        42
    }

    #[async_bounds(Send)]
    async fn send(&self) -> i32 {
        42
    }
}
