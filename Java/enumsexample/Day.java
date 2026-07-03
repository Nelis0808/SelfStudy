package enumsexample;

import java.util.Scanner;

public enum Day {
    MONDAY(1), TUESDAY(2), WEDNESDAY(3); //etc
    
    private final int dayNumber;

    Day(int dayNumber) {
        this.dayNumber = dayNumber;
    }

    public int getDayNumber(){
        return this.dayNumber;
    }

    public void example(){
        System.out.print("Enter day: ");
        Scanner scanner = new Scanner(System.in);
        String response = scanner.nextLine().toUpperCase();
        
        try {
            Day day = Day.valueOf(response);

            switch (day){
                case MONDAY, TUESDAY -> System.out.println("blabla");
                case WEDNESDAY -> System.out.println("bliep");
                default -> System.out.println("None");
            }
        } catch (IllegalArgumentException e) {
            System.out.println("No valid day");
        }
        scanner.close();
    }
}
