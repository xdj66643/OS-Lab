#![no_std]
#![no_main]

#[macro_use]
extern crate user_lib;

use user_lib::{fork, yield_};

#[unsafe(no_mangle)]
fn main() -> i32 {
    let pid = fork();
    if pid == 0 {
        // child: exit immediately, becomes zombie
        // parent already exited without waiting → orphan → initproc reaps
        println!("[test_orphan] child exiting...");
        0
    } else {
        // parent: don't wait, just exit
        // child will be reparented to initproc
        println!("[test_orphan] parent exiting without waiting for child");
        // give child a chance to start first
        yield_();
        0
    }
}
