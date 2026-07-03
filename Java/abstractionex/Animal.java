package abstractionex;

public abstract class Animal {
    // Must be implemented in Children
    abstract void showAge();

    // May be implemented
    void move(){
        System.out.println("The animal is moving!");
    }

    void notimp(){
        System.out.println("This is not implemented in children");
    }
}
