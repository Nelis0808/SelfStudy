// ============================================================
// 06_pointers_and_references.cpp — Pointers & references
//
// RUN:  g++ 06_pointers_and_references.cpp -o out && ./out
//
// THIS is the concept with no real equivalent in Python/JS/Java.
// Take your time here — everything else in C++ is mostly familiar
// syntax; this is the genuinely new idea.
//
// The core fact to hold onto: every variable lives somewhere in
// memory, at an ADDRESS. Normally you don't think about that
// address at all — you just use the variable's name. Pointers and
// references are two ways to work with that address directly.
// ============================================================
#include <iostream>

// A function that takes a parameter "by value" — it gets a COPY.
// Changes inside the function do NOT affect the caller's variable.
void tryToDoubleByValue(int n) {
    n = n * 2;
    // this `n` is a local copy; the original is untouched
}

// A function that takes a parameter "by reference" — & means
// "this parameter refers to the caller's actual variable, not a copy."
void doubleByReference(int& n) {
    n = n * 2;   // this DOES change the caller's variable
}

// A function that takes a POINTER — same idea as a reference, but
// the caller must explicitly pass an address with &, and the function
// must explicitly "dereference" with * to read/write the value.
void doubleByPointer(int* n) {
    *n = *n * 2;   // *n means "the value at the address n points to"
}

int main() {
    // --- Addresses ---
    int x = 10;
    std::cout << "x = " << x << "\n";
    std::cout << "address of x (&x) = " << &x << "\n";  // memory address, looks like 0x...

    // --- A pointer holds an address ---
    int* ptr = &x;               // ptr now "points to" x
    std::cout << "ptr holds address: " << ptr << "\n";
    std::cout << "*ptr (value at that address) = " << *ptr << "\n";

    *ptr = 99;                   // change x indirectly, through the pointer
    std::cout << "after *ptr = 99, x is now: " << x << "\n";

    // --- Pass by value vs reference vs pointer, side by side ---
    int a = 5;
    tryToDoubleByValue(a);
    std::cout << "\nafter tryToDoubleByValue(a): a = " << a << "  (unchanged — it got a copy)\n";

    int b = 5;
    doubleByReference(b);
    std::cout << "after doubleByReference(b): b = " << b << "  (changed!)\n";

    int c = 5;
    doubleByPointer(&c);          // note the & here: "pass the address of c"
    std::cout << "after doubleByPointer(&c): c = " << c << "  (changed!)\n";

    // --- Why this matters in practice ---
    // 1. Efficiency: passing large objects (big strings, vectors) by
    //    reference avoids copying all that data every function call.
    // 2. Letting a function actually modify the caller's variable(s),
    //    rather than just returning one new value.
    //
    // Rule of thumb for now: prefer references (&) over raw pointers (*)
    // when you have the choice — they're safer (can't be "null" the way
    // a pointer can, no separate * syntax to remember). Reach for pointers
    // when you specifically need to represent "maybe no value" or work
    // with dynamic memory (a topic for later, once this feels natural).

    // TRY THIS:
    //  - write a function `void swapValues(int& a, int& b)` that swaps
    //    two ints, and call it on two variables in main
    //  - predict what tryToDoubleByValue vs doubleByReference will print
    //    BEFORE running, then check yourself
    return 0;
}
