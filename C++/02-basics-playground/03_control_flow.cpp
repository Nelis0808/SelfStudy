// ============================================================
// 03_control_flow.cpp — if/else, switch, for, while
//
// RUN:  g++ 03_control_flow.cpp -o out && ./out
//
// If you know if/for/while from any other C-family language
// (Java, JS, C#...), this file will feel almost identical.
// ============================================================
#include <iostream>

int main() {
    // --- if / else if / else ---
    int temperature = 22;
    if (temperature > 30) {
        std::cout << "It's hot.\n";
    } else if (temperature > 15) {
        std::cout << "It's mild.\n";
    } else {
        std::cout << "It's cold.\n";
    }

    // --- switch: good when checking ONE variable against many exact values ---
    int dayNumber = 3;
    switch (dayNumber) {
        case 1:
            std::cout << "Monday\n";
            break;          // without "break", execution "falls through"
        case 2:              // into the next case — usually not what you want
            std::cout << "Tuesday\n";
            break;
        case 3:
            std::cout << "Wednesday\n";
            break;
        default:
            std::cout << "Some other day\n";
    }

    // --- classic for loop ---
    std::cout << "Counting: ";
    for (int i = 1; i <= 5; i++) {
        std::cout << i << " ";
    }
    std::cout << "\n";

    // --- while loop ---
    int countdown = 3;
    std::cout << "Countdown: ";
    while (countdown > 0) {
        std::cout << countdown << " ";
        countdown--;
    }
    std::cout << "liftoff!\n";

    // --- range-based for loop (like Python's "for x in list") ---
    int scores[] = {90, 85, 77, 100};
    int total = 0;
    for (int score : scores) {
        total += score;
    }
    std::cout << "Total score: " << total << "\n";

    // TRY THIS:
    //  - change temperature and re-run to hit each branch
    //  - add a "case 4:" for Thursday to the switch
    //  - rewrite the while loop as a for loop (or vice versa)
    return 0;
}
