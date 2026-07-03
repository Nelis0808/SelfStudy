
import threadingexample.MyRunnable;

public class Main {
    public static void main(String[] args) {
        Thread thread1 = new Thread(new MyRunnable("Ping"));
        Thread thread2 = new Thread(new MyRunnable("Pong"));
        
        System.out.println("Start");

        thread1.start();
        thread2.start();

        try {
            thread1.join();
            thread2.join();
        } catch (InterruptedException e){
            System.out.println("Main thread interrupted");
        }

        System.out.println("Finished");
    }
}