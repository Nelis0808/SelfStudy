public class Animal extends Organism{
    String speak;

    public Animal(){
        System.out.printf("This animal is alive: %b\n", isAlive);
    }

    void eat(){
        System.out.println("Animal is eating!");
    }

    void noise(){
        System.out.printf("The animal is: %s", speak);
    }
}
