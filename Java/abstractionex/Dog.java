package abstractionex;

public class Dog extends Animal {
    String breed = "Corder Bollie";

    public Dog(String breed){
        this.breed = breed;
        move();
    }

    @Override
    public void showAge(){
    }
}
