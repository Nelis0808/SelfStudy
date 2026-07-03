import java.util.InputMismatchException;
import java.util.Scanner;

public class ExceptionsEX {
    public ExceptionsEX() {
        try {
            System.out.println(1 / 0);
        } catch (Exception e) {
            System.out.println("You can't divide by 0!");
        }

        Scanner scanner = new Scanner(System.in);
        int getal1 = 100;
        int getal2;
        int getal3;
        System.out.printf("Voer een getal in om %d door te delen\n", getal1);
        try {
            getal2 = scanner.nextInt();
            getal3 = getal1 / getal2;
        } catch (InputMismatchException e) { // Indiene geen getal
            System.out.println("You can't divide by 0!");
        } finally { // Will always execute
            scanner.close();
        }

        try (Scanner scanner2 = new Scanner(System.in)) {
            System.out.println("Enter number: ");
            int number = scanner.nextInt();
            System.out.println(number);
        } catch (InputMismatchException e) {
            System.out.println("No a number!");
        } catch (ArithmeticException e) {
            System.out.println("Not be divided by 0");
        } catch (Exception e) {
            System.out.println("Something else went wrong");
        } finally {
            System.out.println("Will always excectue");
        }
    }
}
