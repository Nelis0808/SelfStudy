package superex;

public class Person {
    String first, last;

    public Person(String first, String last){
        this.first = first;
        this.last = last;
    }

    public void showName(){
        System.out.printf("The name of the person is: %s %s\n", first, last);
    }
}
