// ============================================================
// hello.cpp
//
// Your first C++ program. This is the "does my setup work?" check.
//
// HOW TO RUN:
//   g++ hello.cpp -o hello   (compiles it into a program called "hello")
//   ./hello                  (runs it — on Windows: hello.exe or .\hello)
//
// See the main README.md, section 4, for a line-by-line explanation.
// ============================================================

#include <iostream>   // gives us std::cout / std::cin for console I/O
#include <string>     // gives us std::string

int main() {
    std::cout << "Hello, world!\n";

    // Let's make it slightly more interesting than the classic example —
    // take input, use a variable, print something back.
    std::string name;
    std::cout << "What's your name? ";
    std::getline(std::cin, name);

    std::cout << "Nice to meet you, " << name << "! Welcome to C++.\n";

    // Try changing something here, then recompile and rerun:
    //  - change the greeting text
    //  - add another std::cout line
    //  - ask for a second piece of input (e.g. their age) and print it too

    return 0;  // 0 = program finished successfully
}
