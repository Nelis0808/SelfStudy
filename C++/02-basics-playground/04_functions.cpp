// ============================================================
// 04_functions.cpp — Functions, overloading, default arguments
//
// RUN:  g++ 04_functions.cpp -o out && ./out
//
// Key difference from Python/JS: every function must declare
// the TYPE it returns, and the type of every parameter.
// ============================================================
#include <iostream>
#include <string>

// A basic function: returnType functionName(paramType paramName, ...)
int add(int a, int b) {
    return a + b;
}

// "void" means the function returns nothing
void greet(std::string name) {
    std::cout << "Hello, " << name << "!\n";
}

// Default arguments: caller can omit trailing parameters
double calculatePrice(double basePrice, double taxRate = 0.21) {
    return basePrice * (1 + taxRate);
}

// Function OVERLOADING: same name, different parameter types/counts.
// The compiler picks the right one based on what you pass in.
// (Python/JS don't have this — only the last definition would "win" there.)
int multiply(int a, int b) {
    return a * b;
}
double multiply(double a, double b) {
    return a * b;
}

int main() {
    std::cout << "add(3, 4) = " << add(3, 4) << "\n";

    greet("Niels");

    std::cout << "price with default 21% tax: " << calculatePrice(100.0) << "\n";
    std::cout << "price with 10% tax: " << calculatePrice(100.0, 0.10) << "\n";

    std::cout << "multiply(2, 3) = " << multiply(2, 3) << "\n";           // uses int version
    std::cout << "multiply(2.5, 4.0) = " << multiply(2.5, 4.0) << "\n";   // uses double version

    // TRY THIS:
    //  - write a function `bool isEven(int n)` and call it in a loop 1..10
    //  - add a third overload of multiply that takes three ints
    return 0;
}
