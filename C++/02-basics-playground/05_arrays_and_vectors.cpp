// ============================================================
// 05_arrays_and_vectors.cpp — Arrays vs std::vector
//
// RUN:  g++ 05_arrays_and_vectors.cpp -o out && ./out
//
// Raw arrays: fixed size, decided at compile time, very low-level.
// std::vector: resizable, the tool you'll actually reach for most
// of the time. Think of it as C++'s answer to a Python list / JS array.
// ============================================================
#include <iostream>
#include <vector>
#include <string>
#include <algorithm>  // for std::sort

int main() {
    // --- Raw array: fixed size ---
    int fixedScores[3] = {90, 85, 77};
    std::cout << "First fixed score: " << fixedScores[0] << "\n";
    // fixedScores has room for exactly 3 ints. No adding a 4th.

    // --- std::vector: resizable array ---
    std::vector<int> scores = {90, 85, 77};
    scores.push_back(100);              // grows the vector by one
    scores.push_back(60);

    std::cout << "All scores: ";
    for (int s : scores) {              // range-based for, same as file 03
        std::cout << s << " ";
    }
    std::cout << "\n";

    std::cout << "Number of scores: " << scores.size() << "\n";
    std::cout << "First score: " << scores[0] << "\n";
    std::cout << "Last score: " << scores.back() << "\n";

    // --- Removing an element ---
    scores.pop_back();  // removes the last element (60)
    std::cout << "After pop_back, count: " << scores.size() << "\n";

    // --- Vectors of other types work the same way ---
    std::vector<std::string> names = {"Ana", "Luis", "Marta"};
    names.push_back("Nelis");
    std::cout << "Names: ";
    for (const std::string& n : names) {   // "const &" = read-only reference,
        std::cout << n << " ";              // avoids copying each string —
    }                                        // see file 06 for what & means
    std::cout << "\n";

    // --- std::algorithm gives you useful ready-made operations ---
    std::sort(scores.begin(), scores.end());
    std::cout << "Sorted scores: ";
    for (int s : scores) std::cout << s << " ";
    std::cout << "\n";

    // TRY THIS:
    //  - add your own name to `names` and print the updated list
    //  - use std::sort with a "greater than" comparator to sort descending
    //    (hint: std::sort(scores.begin(), scores.end(), std::greater<int>());)
    return 0;
}
