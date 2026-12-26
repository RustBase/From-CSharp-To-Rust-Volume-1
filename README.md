# From C# To Rust, Volume 1: Values, Text and Control

The programs for Volume 1 of the cookbook *From C# To Rust* by Abhishek Tara. Each of the 117 recipes has a folder with two complete programs, one in C# and one in Rust, that do the same job.

## Requirements

- Rust 1.99 or later (2024 edition), from <https://rustup.rs>
- The .NET 10 SDK or later, from <https://dotnet.microsoft.com/download>

## Running a recipe

All the Rust programs are one Cargo project. From the `Code` folder, run a recipe by its number. Recipe 2.1 is `r02-01`:

```
cargo run --bin r02-01
```

The C# program is in the recipe's own folder. From that folder:

```
dotnet run
```

The first build downloads the crates that these recipes use, with the crates they depend on:

- `anyhow`: recipe 10.13
- `cached`: recipe 9.14
- `fixed_decimal`: recipe 6.11
- `icu`: recipe 6.11
- `num-bigint`: recipe 3.12
- `rand`: recipe 3.13
- `rust_decimal`: recipe 3.12
- `textwrap`: recipe 7.12
- `unicode-normalization`: recipe 7.13
- `unicode-segmentation`: recipe 7.13

The other recipes use only the standard library.

## Chapters

| Chapter | Title | Recipes |
|---|---|---|
| 2 | [Variables, and thinking in Rust](Code/02-variables-and-thinking-in-rust) | 14 |
| 3 | [Numbers](Code/03-numbers) | 13 |
| 4 | [Booleans, comparison, null](Code/04-booleans-comparison-null) | 11 |
| 5 | [Strings (the type)](Code/05-strings-the-type) | 13 |
| 6 | [Formatting and output](Code/06-formatting-and-output) | 11 |
| 7 | [String operations](Code/07-string-operations) | 14 |
| 8 | [Conditions, loops and switch](Code/08-conditions-loops-and-switch) | 13 |
| 9 | [Methods, lambdas and delegates](Code/09-methods-lambdas-and-delegates) | 14 |
| 10 | [Errors and exceptions](Code/10-errors-and-exceptions) | 14 |

## How the programs relate to the book

Comments such as `Code 2.1.2` give the label of the snippet in the book. Where a recipe has several snippets, one program holds them all. Some Rust programs also contain assertions that check claims made in the recipe, and they print nothing when they pass.

## Corrections

This repository holds the code as printed in the book and does not take pull requests. Corrections are welcome at Hello@ToRust.in.

## License

The code is released under the MIT license. See [LICENSE](LICENSE).
