public class While {
    public While () {
    }

    public void while_loop() {
        int i = 0;
        while (i < 5) {
            System.out.println("i is: " + i);
            i++;
        }
    }

    public void do_while_loop() {
        int i = 0;
        do {
            System.out.println("i is: " + i);
            i++;
        } while (i < 5);
    }
}