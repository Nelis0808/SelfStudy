# Example project: Task Manager

A tiny command-line to-do list. Add tasks, mark them done, list them.
Nothing fancy — the point is to see the concepts from
`02-basics-playground/` working together in a real, if small, program.

## What it demonstrates

| Concept | Where |
|---|---|
| Splitting a class into `.h` (declaration) / `.cpp` (implementation) | `Task.h` / `Task.cpp` |
| `std::vector` as a growable list | `main.cpp` — the `tasks` vector |
| Passing containers by reference (`&`) to avoid copying | every function signature in `main.cpp` |
| `const` correctness (read-only vs mutable access) | `listTasks` takes `const std::vector<Task>&` |
| A menu loop (`while` + `switch`) | `main()` |
| Encapsulation (private data, public methods) | `Task.h` |

## Building & running

**Option A — with `make`** (recommended, needs `make` installed):
```
make
./taskmanager
```

**Option B — plain g++:**
```
g++ src/main.cpp src/Task.cpp -o taskmanager
./taskmanager
```

## Try extending it

Small, self-contained next steps, roughly in order of difficulty:

1. Add a "delete task" menu option.
2. Add a `priority` field (e.g. Low/Medium/High) to `Task`, shown in
   `toDisplayString()`.
3. Save/load the task list to a text file on quit/startup, using
   `<fstream>` (not covered in the playground — a good excuse to read
   [cppreference's fstream page](https://en.cppreference.com/w/cpp/header/fstream)).
4. Sort tasks so incomplete ones show before completed ones, using
   `std::sort` with a custom comparator (see playground file `05`).
