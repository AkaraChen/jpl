# 💥 JPL - A JSON Programming Language

> This whole crazy idea was inspired by the original [JPL by W1LDN16H7](https://github.com/W1LDN16H7/JPL). We saw it and thought, "This is brilliant... but what if it was written in Rust with LLVM?" And so, this beautiful monster was born.

🚀 Welcome to the world’s most beautifully absurd way to write code. Yes, you read that right. We're writing code in JSON, powered by Rust and LLVM.

# 👾 What is JPL?

> ```json
> {
>   "language": "🧠 JPL (JSON Programming Language) is what happens when you stare at LLVM and curly braces for too long and think, 'This could be a programming language.'",
>   "type": "JSON-Based Programming Language",
>   "status": "🔥 Experimental, Minimal, For Geeks",
>   "features": [
>     "✅ Pure JSON syntax",
>     "🧩 Print integers and strings",
>     "📦 Variables and assignment",
>     "📜 If/Else expressions",
>     "🔁 For loops",
>     "🚀 Functions with parameters",
>     "⚙️ Compiled with Rust, JIT with LLVM",
>     "🧙 Are you afraid of braces? You should be."
>   ],
>   "warning": "⚠️ If you're afraid of curly braces, step away!"
> }
> ```

---

⚠️ **Warning for the Bracket-Phobic**

> JPL is **99.9% JSON**, **0.1% mercy**.

> Touch it only if you're brave enough to stare into the abyss of `{}` and live to tell the tale.

---

## 📦 Usage

### Building from Source
1.  **Clone this chaotic project:**
    ```sh
    git clone <YOUR_GITHUB_REPO_URL_HERE>
    cd jpl
    ```
2.  **Build it with Cargo:**
    ```sh
    cargo build
    ```

### Running a JPL file
To compile and immediately run a JPL program, use the `run` command:
```sh
cargo run -- run examples/function.jpl.json
```

### Compiling a JPL file
To compile a JPL program and see the generated LLVM IR without running it, use the `compile` command:
```sh
cargo run -- compile examples/function.jpl.json
```
This will print the beautiful, glorious LLVM IR to your console.

---

## 📖 Sample JPL Code (Yes, this is code)

This is the `function.jpl.json` example that defines a function `print_hello` and then calls it from `main`.

```json
[
  {
    "Type": "Function",
    "Name": "print_hello",
    "Parameters": [
      {
        "Type": "Identifier",
        "Name": "name"
      }
    ],
    "ReturnType": "Void",
    "Body": [
      {
        "Type": "FunctionCall",
        "Name": "println",
        "Arguments": [
          {
            "Type": "String",
            "Value": "Hello"
          },
          {
            "Type": "Identifier",
            "Name": "name"
          }
        ]
      }
    ]
  },
  {
    "Type": "Function",
    "Name": "main",
    "Parameters": [],
    "ReturnType": "Void",
    "Body": [
      {
        "Type": "FunctionCall",
        "Name": "print_hello",
        "Arguments": [
          {
            "Type": "String",
            "Value": "World!"
          }
        ]
      }
    ]
  }
]
```

**Expected Output:**
```
Hello
World!
```

---

## 📚 Examples

Explore the `/examples` directory for more ready-to-run scripts:

-   `math.jpl.json` – Basic arithmetic
-   `comparison.jpl.json` - Comparison operators
-   `variables.jpl.json` – `let` statements and identifiers
-   `if.jpl.json` – `if/else` expressions
-   `for_loop.jpl.json` – `for` loops
-   `function.jpl.json` – The current masterpiece

--- 

## 🎯 Who is this for?
-   JSON geeks who want to troll their colleagues.
-   Rustaceans who love LLVM a little too much.
-   Educators teaching abstract syntax trees and interpreters.
-   Hackers looking for a new esoteric language to conquer.
-   People who just love chaos. 🧨

---

## 🔧 Future Features (If We're Bored)

-   File I/O (read JSON while compiling JSON 😵)
-   A proper standard library.
-   JPL -> WASM compilation.
-   A REPL, because every serious language needs one.
-   Better error messages (maybe).

---

## 🤝 Contribute & Fork

-   Fork this repository.
-   Add your own `.jpl.json` libraries in a `lib/` directory.
-   Write more examples.
-   Tackle one of the future features!
-   Star the project to keep the madness alive!

---

## 📜 License

MIT License — code it, break it, share it. Built for JSON geeks who dare to dream in braces. ❤️
