// ============================================================
// 02_io_and_operators.cpp — Console I/O, operators, namespaces
//
// RUN:  g++ 02_io_and_operators.cpp -o out && ./out
// ============================================================
#include <iostream>

// "using namespace std;" lets you drop the "std::" prefix everywhere
// below. Convenient for small files/learning; in bigger real projects
// most style guides avoid it (it can cause naming clashes), so we're
// showing it here once so you recognise it, but the rest of this kit
// keeps "std::" explicit.
using namespace std;

int main() {
    // --- Output with cout, chained with << ---
    int a = 7, b = 3;
    cout << "a = " << a << ", b = " << b << "\n";

    // --- Arithmetic operators ---
    cout << "a + b = " << (a + b) << "\n";
    cout << "a - b = " << (a - b) << "\n";
    cout << "a * b = " << (a * b) << "\n";
    cout << "a / b = " << (a / b) << "\n";  // INTEGER division: gives 2, not 2.33!
    cout << "a % b = " << (a % b) << "\n";  // modulo: remainder after division

    // Gotcha worth knowing early: dividing two ints gives an int result.
    // To get a decimal answer, make at least one side a double:
    double preciseDivision = static_cast<double>(a) / b;
    cout << "a / b as double = " << preciseDivision << "\n";

    // --- Comparison operators (return bool) ---
    cout << "a > b: "  << (a > b)  << "\n";
    cout << "a <= b: "  << (a <= b)  << "\n";
    cout << "a == b: " << (a == b) << "\n";
    cout << "a != b: " << (a != b) << "\n";

    // --- Logical operators ---
    bool isWeekend = true, isRaining = false;
    cout << "stay in (weekend AND rain): " << (isWeekend && isRaining) << "\n";
    cout << "go out (weekend OR not raining): " << (isWeekend || !isRaining) << "\n";

    // --- Input with cin ---
    cout << "\nEnter two numbers separated by a space: ";
    int x, y;
    cin >> x >> y;   // cin can chain reads just like cout chains writes
    cout << "You entered " << x << " and " << y << ", sum = " << (x + y) << "\n";

    // TRY THIS:
    //  - predict the output of 7 / 2 and 7 % 2 before running, then check
    //  - remove the static_cast<double> line and see what a/b gives instead
    return 0;
}
