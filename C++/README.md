# Learning C++

A starter kit for learning C++, built the same way you'd approach a new
language: a short "why this language" primer, a **runnable** first program
you can poke at immediately, a syntax cheat-sheet to reference while you
work, and one small example project that ties the concepts together.

No prior C++ needed. Basic programming experience (which you already have)
is enough.

---

## 1. Why learn C++ / where it's actually used

[#1-why-learn-c--where-its-actually-used](#1-why-learn-c--where-its-actually-used)

C++ is a **compiled, general-purpose language** that gives you low-level
control (manual memory management, pointers, direct hardware access) *and*
high-level tools (classes, templates, a large standard library) in the same
language. That combination is why it's still the default choice whenever
speed and control matter more than developer convenience:

| Domain | Examples |
|---|---|
| **Game engines** | Unreal Engine, most AAA game code, PlayStation/Xbox/Switch SDKs |
| **Browsers & JS engines** | Chrome, Firefox; Google's V8 (also powers Node.js) |
| **Operating systems** | Large parts of Windows, macOS, and Linux are C/C++ |
| **Databases** | MySQL, PostgreSQL, MongoDB's core |
| **Finance / trading** | High-frequency trading systems, Bloomberg terminal backend |
| **Embedded & robotics** | Cars, medical devices, industrial control, Boston Dynamics robots |
| **Creative & 3D tools** | Photoshop, Illustrator, Maya, Blender's core |
| **Science & space** | CERN's particle-physics analysis code, spacecraft software |

The pattern: **whenever software needs to be fast, predictable, or close to
the hardware, C++ shows up.** Where JavaScript or Python would be too slow
or too memory-hungry, C++ is usually the answer.

The trade-off, and why it has a reputation for being harder than languages
like Python, JS, or Java: **you manage memory yourself** (mostly), and the
compiler is far stricter about types. That's the whole extra layer you're
signing up to learn — everything else (variables, loops, functions,
conditionals) will feel very familiar.

---

## 2. How this kit is organised

[#2-how-this-kit-is-organised](#2-how-this-kit-is-organised)

```
cpp-learning/
├── README.md                    This file — the guide
├── 01-hello-world/               Your first running C++ program
│   └── hello.cpp
├── 02-basics-playground/         One file per core concept, all runnable
│   ├── 01_variables_types.cpp
│   ├── 02_io_and_operators.cpp
│   ├── 03_control_flow.cpp
│   ├── 04_functions.cpp
│   ├── 05_arrays_and_vectors.cpp
│   ├── 06_pointers_and_references.cpp
│   └── 07_structs_and_classes.cpp
├── project-task-manager/          A small, complete example project
│   ├── README.md                   What it does, what it teaches
│   ├── src/
│   │   ├── main.cpp
│   │   ├── Task.h
│   │   └── Task.cpp
│   └── Makefile
└── 03-python-cpp-speedup/         Call C++ from Python (pybind11) + benchmark
    ├── README.md                   Why the Python/C++ boundary isn't free
    ├── build.sh
    ├── benchmark.py
    └── src/speed_demo.cpp
```

**Suggested order:**

1. Read §3–4 below (install a compiler, understand the anatomy of a C++
   file).
2. Run `01-hello-world/hello.cpp`. Confirm your toolchain works.
3. Work through `02-basics-playground/` in numeric order — each file is
   short, runnable on its own, and heavily commented. Change values, break
   things, re-run.
4. Build and read through `project-task-manager/` — a small command-line
   task manager that uses everything from step 3 together.
5. Once the fundamentals feel comfortable, `03-python-cpp-speedup/` shows
   the other big reason people learn C++: calling it from Python to speed
   up hot loops, with a runnable benchmark showing when it actually helps.

---

## 3. Installing a compiler

[#3-installing-a-compiler](#3-installing-a-compiler)

C++ is **compiled**, not interpreted — unlike Python or JS, you turn your
`.cpp` file into a binary *before* running it. Pick your OS:

**Windows**
- Easiest: install [MSYS2](https://www.msys2.org/), then in its terminal:
  `pacman -S mingw-w64-ucrt-x86_64-gcc`
- Or install the "Desktop development with C++" workload in
  [Visual Studio Community](https://visualstudio.microsoft.com/) (free).

**macOS**
```
xcode-select --install
```
This gives you `clang`, Apple's C++ compiler, via the command line tools.

**Linux (Debian/Ubuntu)**
```
sudo apt update && sudo apt install build-essential
```

Verify it worked:
```
g++ --version
```
(or `clang++ --version` on macOS)

No local install? Use an online compiler like
[Compiler Explorer](https://godbolt.org/) or
[replit.com](https://replit.com/) while you get set up.

---

## 4. Anatomy of a C++ program

[#4-anatomy-of-a-c-program](#4-anatomy-of-a-c-program)

```cpp
#include <iostream>              // (1) bring in a library

int main() {                     // (2) every C++ program starts here
    std::cout << "Hi there!\n";  // (3) do something
    return 0;                    // (4) tell the OS "it worked"
}
```

1. **`#include <iostream>`** — C++'s standard library is split into
   headers. `<iostream>` gives you console input/output (`cin`/`cout`).
   You only pay for what you include.
2. **`int main()`** — the entry point. Execution always starts here,
   no matter how many other files/functions exist. It returns an `int`
   (exit code) to the operating system.
3. **`std::cout << ...`** — `cout` ("character output") is how you print.
   `std` is the *namespace* the standard library lives in — that's what
   the `std::` prefix means (see the playground file 2 for a shortcut).
4. **`return 0;`** — `0` conventionally means "no error." This is optional
   for `main` specifically (it defaults to 0), but good habit elsewhere.

Compiling and running from a terminal:
```
g++ hello.cpp -o hello    # compile "hello.cpp" into an executable "hello"
./hello                   # run it   (Windows: hello.exe or .\hello)
```

Compare that to Python/JS: there, `python file.py` or `node file.js` reads
and executes the source directly, every time. In C++, compiling is a
separate step that produces a standalone binary — that's part of why C++
programs run faster: all the translation work happens once, ahead of time.

---

## 5. Core concepts cheat-sheet

[#5-core-concepts-cheat-sheet](#5-core-concepts-cheat-sheet)

Everything below has a matching runnable file in `02-basics-playground/`.

### Variables & types
C++ is **statically typed**: you declare a variable's type, and it can't
change later (unlike Python/JS).
```cpp
int age = 25;           // whole numbers
double price = 19.99;   // decimals
char grade = 'A';       // single character
bool isActive = true;   // true/false
std::string name = "Ana"; // text (needs #include <string>)
```

### Input / output
```cpp
std::cout << "Enter your age: ";
int age;
std::cin >> age;
std::cout << "You are " << age << " years old\n";
```

### Control flow
Same logic as most languages, C-style syntax:
```cpp
if (age >= 18) { ... } else { ... }
for (int i = 0; i < 5; i++) { ... }
while (condition) { ... }
```

### Functions
```cpp
int add(int a, int b) {   // return type must be declared
    return a + b;
}
```

### Arrays & `std::vector`
Raw arrays are fixed-size and low-level; `std::vector` is the
"batteries-included" resizable array you'll use 95% of the time — the
rough equivalent of a Python list or JS array.
```cpp
std::vector<int> scores = {90, 85, 77};
scores.push_back(100);   // grows automatically
```

### Pointers & references — the "new" thing coming from other languages
This is the concept with no direct equivalent in Python/JS/Java. A
**pointer** stores a memory address instead of a value:
```cpp
int x = 10;
int* ptr = &x;   // ptr holds the ADDRESS of x
*ptr = 20;       // "dereference": change the value at that address
                 // x is now 20
```
A **reference** is a safer alias for an existing variable — no separate
"address" syntax to juggle:
```cpp
void doubleIt(int& n) {  // & means "reference to"
    n = n * 2;
}
int x = 10;
doubleIt(x);   // x is now 20 — no return value needed
```
This is genuinely the biggest conceptual jump from garbage-collected
languages. Take it slow — file `06` in the playground is entirely devoted
to it.

### Structs & classes
```cpp
class Dog {
public:
    std::string name;
    void bark() { std::cout << name << " says woof!\n"; }
};

Dog d;
d.name = "Rex";
d.bark();
```
If you've used classes in Python/Java, this will feel familiar — C++ adds
explicit `public`/`private` access control and a stronger split between a
class's declaration (`.h` file) and its implementation (`.cpp` file), which
the example project demonstrates.

---

## 6. Where to go next

[#6-where-to-go-next](#6-where-to-go-next)

- [learncpp.com](https://www.learncpp.com/) — the most thorough free C++
  course available, goes far deeper than this kit.
- [cppreference.com](https://en.cppreference.com/) — the definitive
  language/library reference (dense, but authoritative — bookmark it).
- [W3Schools C++](https://www.w3schools.com/cpp/) — short, example-driven
  pages per topic, good for quick lookups while coding.
- [Compiler Explorer](https://godbolt.org/) — paste code, run it instantly
  in the browser, no install needed.

**Suggested next steps after this kit:** loops/recursion practice
problems, then a slightly bigger project (a simple game like tic-tac-toe,
or a file-based note-taking tool) to force you to structure code across
multiple files on your own.
