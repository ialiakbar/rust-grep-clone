# MyGrep - Rust Grep Clone

A high-performance grep clone written in Rust as part of an Operating Systems course project. This tool provides fast text searching capabilities with support for regex patterns, multi-threading, and colored output.

## Features

- **Pattern Matching**: Support for both literal string and regex pattern matching
- **Multi-threading**: Configurable thread pool for parallel file processing
- **Directory Traversal**: Recursive directory searching with configurable depth
- **Colored Output**: Highlighted matches with ANSI color codes
- **Flexible Search**: Search in file contents or file/directory names only
- **Invert Matching**: Find lines that don't match the pattern
- **Line Numbers**: Display line numbers for matched content
- **Performance**: Optimized for large file systems and multiple files

## Usage

```bash
# Basic usage
./mygrep PATTERN [PATH]

# Search with regex
./mygrep -r "pattern.*regex" /path/to/search

# Multi-threaded search with custom thread count
./mygrep -t 8 "search_term" /path/to/files

# Search only in file/directory names
./mygrep -o "filename" /path/to/directory

# Invert match (find lines that don't contain pattern)
./mygrep -i "exclude_this" /path/to/files

# Show line numbers
./mygrep -n "pattern" /path/to/files

# Limit search depth
./mygrep -d 3 "pattern" /path/to/directory
```

## Command Line Options

- `PATTERN`: The pattern to search for (required)
- `PATH`: File or directory to search in (optional, defaults to current directory)
- `-i, --invert`: Invert match (find lines that don't match)
- `-o, --onlynames`: Search only in file and directory names
- `-n, --lines`: Display line numbers for matches
- `-r, --regex`: Enable regex mode
- `-t, --threads <NUM>`: Number of threads to use (default: 4)
- `-d, --depth <NUM>`: Maximum directory search depth (default: 4)

## Building

```bash
# Build the project
cargo build --release

# Run directly with cargo
cargo run -- "pattern" /path/to/search
```

## Dependencies

- `clap`: Command-line argument parsing
- `regex`: Regular expression support
- `walkdir`: Directory traversal
- `threadpool`: Multi-threading support
- `ansi_term`: Colored terminal output

## Performance

This implementation leverages Rust's performance characteristics and multi-threading to provide fast text searching across large file systems. The thread pool architecture allows for efficient parallel processing of multiple files.

## Course Context

This project was developed as part of an Operating Systems course, demonstrating concepts such as:
- File system operations
- Multi-threading and concurrency
- Process management
- System programming in Rust