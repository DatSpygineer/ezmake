# EzMake
A Lua 5.5 based build automation system, to help with file generation and other cli tools.

## Dependencies
There is no extenral dependencies, besides the cargo package `mlua` from "crates.io".

## How to build
Simply just run `cargo build`

**TODO**: Expain more about the build artifacts

## How to use
Define your tasks in a `make.lua` file (see the example or the [User Guide](docs/userguide.md))
You can execute tasks using the command line command `ezmake my_task arg1 arg2`.

If you need more information about the arguments, use `ezmake -h` or `ezmake --help`, or check the [User Guide](docs/userguide.md).

## Why?
I have been working with make for quite a long time now, and even after years, it doesn't fails to frustrate me at times.
So, I have decided to make a system similar to make, that uses a more easy to use and understand.
