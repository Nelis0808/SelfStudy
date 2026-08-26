// ============================================================
// 01_variables_types.cpp — Variables & basic types
//
// RUN:  g++ 01_variables_types.cpp -o out && ./out
//
// C++ is STATICALLY TYPED: every variable's type is fixed at
// declaration and checked by the compiler before your program
// ever runs. Compare to Python/JS, where a variable can hold a
// number, then later a string, with no complaints.
// ============================================================
#include <iostream>
#include <string>

int main() {
    // --- The core numeric/text/bool types ---
    int age = 25;                 // whole numbers, no decimals
    double price = 19.99;         // decimal numbers (use double by default)
    float weight = 70.5f;         // like double, but less precise — the
                                   // trailing 'f' tells the compiler this
                                   // literal is a float, not a double
    char grade = 'A';             // ONE character, single quotes
    bool isStudent = true;        // true / false
    std::string city = "Sevilla"; // text — needs #include <string>

    std::cout << "age: "       << age       << "\n";
    std::cout << "price: "     << price     << "\n";
    std::cout << "weight: "    << weight    << "\n";
    std::cout << "grade: "     << grade     << "\n";
    std::cout << "isStudent: " << isStudent << "\n";  // prints 1, not "true"
    std::cout << "city: "      << city      << "\n";

    // --- const: a variable that cannot change after initialization ---
    const double PI = 3.14159;
    // PI = 3.0;  // <-- uncommenting this line would be a COMPILE ERROR

    // --- Type mismatches are caught at compile time, not runtime ---
    // int oops = "hello";   // <-- uncomment this: won't even compile.
    // This is the main safety net static typing gives you: whole classes
    // of bugs get caught before the program ever runs, not in production.

    // --- auto: let the compiler infer the type ---
    // Useful, but the type is still fixed once — it's not dynamic typing.
    auto score = 95;        // compiler infers: int
    auto ratio = 0.5;       // compiler infers: double
    std::cout << "score (auto int): " << score << "\n";
    std::cout << "ratio (auto double): " << ratio << "\n";

    // TRY THIS:
    //  - add a variable for your own age/name/favourite number
    //  - uncomment the "oops" line above and try to compile — read the
    //    error message the compiler gives you, that's a skill in itself
    return 0;
}
