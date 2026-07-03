public class Case_EX {
    private String day = "Monday";

    public Case_EX() {
        switch (day) {
            case "Monday" -> System.out.println("It's Monday");
            case "Tuesday" -> System.out.println("It's Tuesday");
            //
            case "Saturday", "Sunday" -> {
                String test = "test";
                System.out.println("It's the weekend" + test);
            } 
            default -> System.out.println("It's not a correct day");
        }
    }
}