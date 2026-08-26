// ============================================================
// 07_structs_and_classes.cpp — structs, classes, constructors
//
// RUN:  g++ 07_structs_and_classes.cpp -o out && ./out
//
// If you've used classes in Python or Java, this will feel
// familiar, with two C++-specific additions: explicit
// public/private access, and constructors that look like
// regular functions named after the class.
// ============================================================
#include <iostream>
#include <string>

// --- struct: a simple bundle of related data, all public by default ---
struct Point {
    int x;
    int y;
};

// --- class: like a struct, but private by default, and usually has
//     behaviour (methods) attached, not just data ---
class BankAccount {
    private:
        // private = only accessible from inside this class's own methods.
        // Hiding the raw balance and forcing access through methods (below)
        // is called "encapsulation" — it stops other code from setting the
        // balance to something invalid directly.
        double balance;
        std::string owner;

    public:
        // Constructor: runs automatically when a BankAccount is created.
        // Same name as the class, no return type.
        BankAccount(std::string ownerName, double balance) {
            owner = ownerName;
            this->balance = balance;
        }

        void deposit(double amount) {
            if (amount > 0) {
                balance += amount;
            }
        }

        bool withdraw(double amount) {
            if (amount > 0 && amount <= balance) {
                balance -= amount;
                return true;
            }
            std::cout << "Withdrawal denied: insufficient funds.\n";
            return false;
        }

        // A "getter" — read-only access to private data from outside
        double getBalance() const {   // "const" promises this method won't
            return balance;            // modify the object
        }

        void printSummary() const {
            std::cout << owner << "'s balance: " << balance << "\n";
        }
};

int main() {
    // --- Using the struct ---
    Point p1 = {3, 4};
    std::cout << "Point: (" << p1.x << ", " << p1.y << ")\n";

    // --- Using the class ---
    BankAccount account("Nelis", 100.0);
    account.printSummary();

    account.deposit(50);
    account.printSummary();

    account.withdraw(30);
    account.printSummary();

    account.withdraw(1000);   // should be denied — not enough funds

    // account.balance = 999;  // <-- uncomment: COMPILE ERROR, balance is private.
    // This is the point of encapsulation: the only way to change balance
    // is through deposit()/withdraw(), which enforce the rules.

    // TRY THIS:
    //  - add a `std::string owner` getter method, call it in main
    //  - add a `transferTo(BankAccount& other, double amount)` method that
    //    withdraws from this account and deposits into another
    return 0;
}
