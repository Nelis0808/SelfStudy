// ============================================================
// Task.h — the DECLARATION of the Task class.
//
// C++ classes are normally split into two files:
//   .h  (header)      — WHAT the class looks like: its data and the
//                        signatures of its methods. Other files that
//                        need to use Task only need to #include this.
//   .cpp (source)      — HOW each method actually works.
//
// This separation is a C++-specific habit (Python/JS keep everything
// in one file). It exists so that multiple .cpp files in a project
// can share a class without recompiling its implementation everywhere
// it's used — mostly a historical/build-speed reason, but it's the
// convention you'll see in essentially every real C++ codebase.
// ============================================================
#ifndef TASK_H
#define TASK_H
// The #ifndef/#define/#endif above is an "include guard": it stops this
// file's contents being pasted in twice if something #includes it more
// than once (which happens easily in bigger projects). Every header
// needs one.

#include <string>

class Task {
private:
    std::string description;
    bool done;

public:
    // Constructor: how a Task is created
    Task(std::string description);

    // Methods (implemented in Task.cpp)
    void markDone();
    bool isDone() const;
    std::string getDescription() const;

    // Returns a one-line printable form, e.g. "[x] Buy groceries"
    std::string toDisplayString() const;
};

#endif  // TASK_H
