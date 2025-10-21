# Word Counter CLI

[![Rust Build](https://github.com/<YOUR_USERNAME>/word_counter/actions/workflows/rust.yml/badge.svg)](https://github.com/<YOUR_USERNAME>/word_counter/actions/workflows/rust.yml)

A simple, fast command-line utility written in Rust to count lines, words, and characters in a file, similar to the Unix `wc` command.

This project serves as a practical example of building a command-line tool in Rust, demonstrating core concepts such as file I/O, error handling, command-line argument parsing with `clap`, and unit testing.

## Features

-   Counts lines, words, and characters in a text file.
-   Blazingly fast, thanks to Rust.
-   Clear, user-friendly output.
-   Cross-platform (Windows, macOS, Linux).

## Prerequisites

You need to have the Rust toolchain installed. If you don't have it, you can install it from [rust-lang.org](https://www.rust-lang.org/tools/install).

## Installation & Usage

1.  **Clone the repository:**
    ```sh
    git clone https://github.com/<YOUR_USERNAME>/word_counter.git
    cd word_counter
    ```

2.  **Build the project in release mode:**
    ```sh
    cargo build --release
    ```
    The executable will be located at `target/release/word_counter`.

3.  **Run the tool:**
    Provide the path to the file you want to analyze.

    For example, to count the contents of this `README.md` file:
    ```sh
    ./target/release/word_counter README.md
    ```

    **Example Output:**
    ```
         Lines     Words     Chars File
            70       330      2051 README.md
    ```

## Running Tests

This project includes unit tests for the core counting logic. To run them, use the following command:

```sh
cargo test
```

## Project Structure

The project is intentionally structured to separate concerns, a common practice in Rust development:

-   `src/main.rs`: Handles the "application" layer. This includes parsing command-line arguments, reading the file, handling user-facing errors, and printing the final output.
-   `src/lib.rs`: Contains the core "library" logic. The actual counting function is here, making it reusable and easy to test independently of the command-line interface.

## License

This project is licensed under the MIT License. See the `LICENSE` file for details.
