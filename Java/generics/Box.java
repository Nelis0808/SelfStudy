package generics;

// Box<String, Double> product = new Box("apple", 0.50);

public class Box<T, U> {
    T item; // Dont know datatype
    U price;

    public void setItem(T item, U price) {
        this.item = item;
        this.price = price;
    }
    public T getItem(){
        return this.item;
    }
    public U getPrice(){
        return this.price;
    }
}
