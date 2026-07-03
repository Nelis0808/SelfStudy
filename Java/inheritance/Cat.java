public class Cat extends Animal {
    int lives = 9;

    public Cat(){
        this.speak = "meow";
    }

    public void showLives(){
        System.out.printf("The cat has %d lives left!", lives);
    }
}
