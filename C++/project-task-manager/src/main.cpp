// ============================================================
// main.cpp — a small command-line task manager.
//
// Ties together everything from the playground:
//   - classes (Task)
//   - std::vector (the task list)
//   - functions
//   - control flow (the main menu loop)
//   - references (passing the vector around without copying it)
//
// RUN (from the project-task-manager/ folder):
//   make          (builds using the Makefile)
//   ./taskmanager
//
// or without make:
//   g++ src/main.cpp src/Task.cpp -o taskmanager && ./taskmanager
// ============================================================
#include <iostream>
#include <vector>
#include <string>
#include "Task.h"

// Takes the task list BY REFERENCE (see playground file 06) so we're
// editing the caller's actual vector, not a throwaway copy of it.
void printMenu() {
    std::cout << "\n--- Task Manager ---\n";
    std::cout << "1. Add task\n";
    std::cout << "2. Mark task done\n";
    std::cout << "3. List tasks\n";
    std::cout << "4. Quit\n";
    std::cout << "Choose an option: ";
}

void addTask(std::vector<Task>& tasks) {
    std::cin.ignore();  // clear the leftover newline from the previous cin >>
    std::cout << "Task description: ";
    std::string description;
    std::getline(std::cin, description);
    tasks.push_back(Task(description));
    std::cout << "Added.\n";
}

void markTaskDone(std::vector<Task>& tasks) {
    if (tasks.empty()) {
        std::cout << "No tasks yet.\n";
        return;
    }
    for (size_t i = 0; i < tasks.size(); i++) {
        std::cout << i + 1 << ". " << tasks[i].toDisplayString() << "\n";
    }
    std::cout << "Which task number is done? ";
    int choice;
    std::cin >> choice;
    if (choice >= 1 && choice <= static_cast<int>(tasks.size())) {
        tasks[choice - 1].markDone();
        std::cout << "Marked done.\n";
    } else {
        std::cout << "Invalid task number.\n";
    }
}

void listTasks(const std::vector<Task>& tasks) {
    if (tasks.empty()) {
        std::cout << "No tasks yet.\n";
        return;
    }
    std::cout << "\nYour tasks:\n";
    for (const Task& t : tasks) {
        std::cout << "  " << t.toDisplayString() << "\n";
    }
}

int main() {
    std::vector<Task> tasks;
    bool running = true;

    std::cout << "Welcome to your C++ task manager!\n";

    while (running) {
        printMenu();
        int choice;
        std::cin >> choice;

        switch (choice) {
            case 1:
                addTask(tasks);
                break;
            case 2:
                markTaskDone(tasks);
                break;
            case 3:
                listTasks(tasks);
                break;
            case 4:
                std::cout << "Goodbye!\n";
                running = false;
                break;
            default:
                std::cout << "Not a valid option, try again.\n";
        }
    }

    return 0;
}
