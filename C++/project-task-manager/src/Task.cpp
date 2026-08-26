// ============================================================
// Task.cpp — the IMPLEMENTATION of the Task class declared in Task.h
//
// Notice the "Task::" prefix before each method name — it means
// "this is the markDone method that belongs to the Task class."
// ============================================================
#include "Task.h"   // quotes (not <>) mean "look in this project first"

Task::Task(std::string description) {
    this->description = description;   // "this->" refers to the object
    done = false;                      // itself, to disambiguate from the
}                                       // parameter of the same name

void Task::markDone() {
    done = true;
}

bool Task::isDone() const {
    return done;
}

std::string Task::getDescription() const {
    return description;
}

std::string Task::toDisplayString() const {
    std::string marker = done ? "[x]" : "[ ]";
    return marker + " " + description;
}
